use super::*;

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
        && seg
            .bytes()
            .all(|b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == DOCS_BYTE_DASH)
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

/// Validates that a digest string is a 64-character lowercase hexadecimal SHA-256 hash.
///
/// # Arguments
///
/// - `&str` - Candidate SHA-256 digest string.
///
/// # Returns
///
/// - `bool` - `true` when properly formatted.
fn is_valid_sha256_hex(digest: &str) -> bool {
    digest.len() == 64
        && digest
            .bytes()
            .all(|b: u8| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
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
pub fn parse_catalog_artifacts_json(raw: &str) -> Result<Vec<DocsCatalogArtifact>, String> {
    let val: Value = serde_json::from_str(raw).map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    if val.get(DOCS_CATALOG_FIELD_SUCCESS).and_then(Value::as_bool) == Some(false) {
        return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
    }
    let container: &Value = val
        .get(DOCS_CATALOG_FIELD_DATA)
        .filter(|v: &&Value| v.is_object())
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
        if !is_valid_sha256_hex(&sha256) {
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
pub fn format_catalog_bytes(bytes: u64) -> String {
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
pub fn format_catalog_utc(timestamp: i64) -> String {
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

/// Navigates to an internal documentation route or delegates external URLs cleanly.
///
/// # Arguments
///
/// - `&str` - Clicked Markdown link or button destination.
/// - `&DocSite` - Loaded documentation site for internal route resolution.
/// - `Signal<String>` - Active route signal.
/// - `Signal<String>` - Active TOC anchor slug signal.
fn navigate_doc_href(
    href: &str,
    site: &DocSite,
    active_route: Signal<String>,
    active_toc_slug: Signal<String>,
) {
    let trimmed: &str = href.trim();
    if trimmed.is_empty() {
        return;
    }
    if let Some(anchor) = trimmed.strip_prefix('#') {
        if !anchor.is_empty() {
            let _: bool = active_toc_slug.set_if_changed(anchor.to_string());
        }
        return;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(DOCS_URL_SCHEME_HTTP)
        || lower.starts_with(DOCS_URL_SCHEME_HTTPS)
        || lower.starts_with(DOCS_URL_SCHEME_MAILTO)
    {
        #[cfg(target_arch = "wasm32")]
        open_browser_url(trimmed, true);
        return;
    }
    if let Some(page) = site.find_by_route(trimmed) {
        let _: bool = active_route.set_if_changed(page.get_route().clone());
        let _: bool = active_toc_slug.set_if_changed(String::new());
        return;
    }
    let clean: &str = trimmed
        .split('#')
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches(".md")
        .trim_end_matches(".html")
        .trim_end_matches('/');
    if let Some(page) = site.find_by_route(clean) {
        let _: bool = active_route.set_if_changed(page.get_route().clone());
        let _: bool = active_toc_slug.set_if_changed(String::new());
    } else {
        #[cfg(target_arch = "wasm32")]
        open_browser_url(trimmed, false);
    }
}

/// Triggers an asynchronous browser `fetch("/api/page-artifacts")` request populating `state` catalog signals on WebAssembly.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state receiving parsed artifacts or error status.
#[cfg(target_arch = "wasm32")]
fn trigger_wasm_catalog_fetch(state: &DocsViewerState) {
    let items_sig: Signal<Vec<DocsCatalogArtifact>> = state.get_catalog_items();
    let loading_sig: Signal<bool> = state.get_catalog_loading();
    let error_sig: Signal<bool> = state.get_catalog_error();
    let _: bool = loading_sig.set_if_changed(true);
    let _: bool = error_sig.set_if_changed(false);
    spawn_local(async move {
        let fetched: Result<Vec<DocsCatalogArtifact>, String> = fetch_catalog_wasm().await;
        let _: bool = loading_sig.set_if_changed(false);
        match fetched {
            Ok(list) => {
                let _: bool = items_sig.set(list);
                let _: bool = error_sig.set_if_changed(false);
            }
            Err(_) => {
                let _: bool = error_sig.set_if_changed(true);
            }
        }
        let _: u64 = wasm_docs_tick(0.0);
    });
}

/// Fetches `/api/page-artifacts` via `window.fetch` using `js_sys::Reflect` so zero extra `web-sys` features are required.
///
/// # Returns
///
/// - `Result<Vec<DocsCatalogArtifact>, String>` - Parsed public catalog entries or failure reason.
#[cfg(target_arch = "wasm32")]
async fn fetch_catalog_wasm() -> Result<Vec<DocsCatalogArtifact>, String> {
    let win: Window = window().ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let fetch_val: JsValue = Reflect::get(&win, &JsValue::from_str(WEB_JS_FETCH))
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let fetch_fn: Function = fetch_val
        .dyn_into::<Function>()
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let promise_val: JsValue = fetch_fn
        .call1(&win, &JsValue::from_str(DOCS_CATALOG_API_PATH))
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let promise: Promise = promise_val
        .dyn_into::<Promise>()
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let resp: JsValue = JsFuture::from(promise)
        .await
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let ok_flag: bool = Reflect::get(&resp, &JsValue::from_str(WEB_JS_OK))
        .ok()
        .and_then(|v: JsValue| v.as_bool())
        .unwrap_or(false);
    if !ok_flag {
        return Err(DOCS_CATALOG_ERR_SHAPE.to_string());
    }
    let text_val: JsValue = Reflect::get(&resp, &JsValue::from_str(WEB_JS_TEXT))
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let text_fn: Function = text_val
        .dyn_into::<Function>()
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let text_promise_val: JsValue = text_fn
        .call0(&resp)
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let text_promise: Promise = text_promise_val
        .dyn_into::<Promise>()
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let body_val: JsValue = JsFuture::from(text_promise)
        .await
        .map_err(|_| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    let body_str: String = body_val
        .as_string()
        .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
    parse_catalog_artifacts_json(&body_str)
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
pub fn mount_docs_catalog(state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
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
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let p: ThemePalette = live_tok.get_palette();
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
            let on_retry = move |_: &UiEvent| {
                #[cfg(target_arch = "wasm32")]
                trigger_wasm_catalog_fetch(&retry_state);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _: bool = retry_state.get_catalog_error().set_if_changed(false);
                }
            };
            return vec![view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_SM
                    }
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
            }];
        }
        if items.is_empty() {
            return vec![view! {
                EuvEmpty {
                    title: title_lbl.to_string()
                    description: format!("{DOCS_CATALOG_EMPTY_EN} ({DOCS_CATALOG_CARD_CLASS})")
                    tokens: live_tok
                }
            }];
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
            let sha_open_sig: Signal<bool> = Signal::new(false);
            let on_copy_sha = move |_: &UiEvent| {
                let ctx: Context = current_context();
                let _: bool = ctx.copy_to_clipboard(&sha_copy_val);
                let _: bool = copied_sig.set_if_changed(true);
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
            let on_open_art = move |_: &UiEvent| {
                let _: bool = opened_sig.set_if_changed(open_href.clone());
                #[cfg(target_arch = "wasm32")]
                open_browser_url(&open_href, true);
            };
            let sha_body: NodeId = view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_XS
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            font_family: FontFamily::Monospace
                            color: p.get_muted_foreground()
                            selectable: true
                        }
                        { sha_full }
                    }
                    EuvButton {
                        label: DOCS_CATALOG_SHA_COPY.to_string()
                        tokens: live_tok
                        on_click: on_copy_sha
                    }
                    text {
                        style: {
                            font_size: 11.0
                            color: p.get_muted_foreground()
                        }
                        { copy_lbl_fn }
                    }
                }
            };
            let card_hov: Signal<bool> = Signal::new(false);
            let on_card_enter = move |_: &UiEvent| {
                let _: bool = card_hov.set_if_changed(true);
            };
            let on_card_leave = move |_: &UiEvent| {
                let _: bool = card_hov.set_if_changed(false);
            };
            let card_wrap_style = move || -> Style {
                let tok: ThemeTokens = use_live_tokens(tokens);
                let lp: ThemePalette = tok.get_palette();
                let lg: ThemeGeometry = tok.get_geometry();
                let hovered: bool = card_hov.get();
                let border_c: Color = if hovered {
                    lp.get_primary()
                } else {
                    COLOR_TRANSPARENT
                };
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .radius(lg.get_radius_lg())
                    .border(if hovered { 1.0 } else { 0.0 }, border_c)
                    .overflow(Overflow::Hidden)
                    .cursor(CursorIcon::Pointer)
            };
            let card_node: NodeId = view! {
                column {
                    bind_style: card_wrap_style
                    role: A11yRole::Link
                    a11y_label: art_name.clone()
                    on_click: on_open_art
                    on_pointer_enter: on_card_enter
                    on_pointer_leave: on_card_leave
                    EuvCard {
                        title: art_name
                        subtitle: updated_tag
                        tokens: live_tok
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                flex_wrap: FlexWrap::Wrap
                                gap: SPACE_XS
                                align: AlignItems::Center
                            }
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
                            style: {
                                width: Length::Percent(100.0)
                                stop_event_propagation: true
                            }
                            EuvCollapsible {
                                open: sha_open_sig
                                title: "SHA-256".to_string()
                                content: sha_body
                                tokens: live_tok
                            }
                        }
                    }
                }
            };
            cards.push(card_node);
        }
        cards
    };
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_SM
            }
            role: A11yRole::Region
            a11y_label: DOCS_CATALOG_CARD_CLASS.to_string()
            EuvHeader {
                title: title_lbl.to_string()
                subtitle: DOCS_CATALOG_API_PATH.to_string()
                tokens: tokens
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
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
pub fn asset_base_for_locale_prefix(locale_prefix: &str) -> String {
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
pub fn resolve_locale_switch_href(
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
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 24.0;
    let sw: f32 = (1.75 * u).clamp(1.2, 2.0);
    (ox, oy, u, sw)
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
fn docs_rounded_stroke(dl: &mut DisplayList, from: Point, to: Point, color: Color, width: f32) {
    let cap_r: f32 = (width * 0.48).max(0.45);
    dl.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
    dl.push(DrawCommand::Circle {
        center: from,
        radius: cap_r,
        color,
    });
    dl.push(DrawCommand::Circle {
        center: to,
        radius: cap_r,
        color,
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
pub fn docs_scheme_display_label(scheme: DesignScheme) -> &'static str {
    match scheme {
        DesignScheme::Shadcn => "Shadcn",
        DesignScheme::Cupertino => "Cupertino",
        DesignScheme::Material => "Material",
        DesignScheme::Fluent => "Fluent",
        DesignScheme::AntDesign => "Ant Design",
        DesignScheme::Bootstrap => "Bootstrap",
        DesignScheme::DaisyUi => "DaisyUI",
        DesignScheme::Geist => "Geist",
        DesignScheme::HeroUi => "HeroUI",
        DesignScheme::Linear => "Linear",
        DesignScheme::Mantine => "Mantine",
        DesignScheme::Monochrome => "Monochrome",
        DesignScheme::Notion => "Notion",
        DesignScheme::Park => "Park UI",
        DesignScheme::Radix => "Radix",
        DesignScheme::Stripe => "Stripe",
        DesignScheme::Supabase => "Supabase",
    }
}

/// Draws a Lucide-grade 24×24 search magnifying glass icon into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_search_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let (ox, oy, u, sw): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let lens_d: f32 = 13.6 * u;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(ox + 4.2 * u, oy + 4.2 * u, lens_d, lens_d),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(sw, color),
    });
    docs_rounded_stroke(
        dl,
        Point::new(ox + 16.0 * u, oy + 16.0 * u),
        Point::new(ox + 20.2 * u, oy + 20.2 * u),
        color,
        sw,
    );
}

/// Draws a Lucide-grade 24×24 `Globe` multi-language vector icon (outer circle, equator, and dual meridian arcs) into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_globe_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let (ox, oy, u, sw): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * u;
    let cy: f32 = oy + 12.0 * u;
    let r: f32 = 9.0 * u;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(sw, color),
    });
    dl.push(DrawCommand::Line {
        from: Point::new(cx - r + sw * 0.4, cy),
        to: Point::new(cx + r - sw * 0.4, cy),
        color,
        width: sw,
    });
    let rx: f32 = 4.2 * u;
    let steps: usize = 16;
    for sign in [-1.0_f32, 1.0_f32].into_iter() {
        let mut prev: Point = Point::new(cx, cy - r);
        for s in 1..=steps {
            let t: f32 = (s as f32) / (steps as f32);
            let ang: f32 = -FRAC_PI_2 + t * PI;
            let px: f32 = cx + sign * rx * ang.cos();
            let py: f32 = cy + r * ang.sin();
            let cur: Point = Point::new(px, py);
            dl.push(DrawCommand::Line {
                from: prev,
                to: cur,
                color,
                width: sw,
            });
            prev = cur;
        }
    }
}

/// Draws a Lucide-grade 24×24 `Palette` vector icon with an active theme accent swatch dot into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
/// - `Color` - Active theme primary accent color rendered inside the swatch dot.
fn draw_docs_palette_icon(bounds: Rect, dl: &mut DisplayList, color: Color, accent: Color) {
    let (ox, oy, u, sw): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * u;
    let cy: f32 = oy + 12.0 * u;
    let r: f32 = 9.0 * u;
    let start_ang: f32 = 0.46;
    let end_ang: f32 = TAU - 0.14;
    let arc_steps: usize = 28;
    let mut prev: Point = Point::new(cx + r * start_ang.cos(), cy + r * start_ang.sin());
    for s in 1..=arc_steps {
        let t: f32 = (s as f32) / (arc_steps as f32);
        let a: f32 = start_ang + (end_ang - start_ang) * t;
        let cur: Point = Point::new(cx + r * a.cos(), cy + r * a.sin());
        dl.push(DrawCommand::Line {
            from: prev,
            to: cur,
            color,
            width: sw,
        });
        prev = cur;
    }
    let notch: [Point; 4] = [
        prev,
        Point::new(ox + 16.4 * u, oy + 12.8 * u),
        Point::new(ox + 14.5 * u, oy + 15.2 * u),
        Point::new(cx + r * start_ang.cos(), cy + r * start_ang.sin()),
    ];
    for i in 0..3usize {
        dl.push(DrawCommand::Line {
            from: notch[i],
            to: notch[i + 1],
            color,
            width: sw,
        });
    }
    let dot_r: f32 = (1.35 * u).max(1.0);
    for &(dx, dy) in [(7.6_f32, 10.0_f32), (11.2, 6.8), (15.6, 8.6)].iter() {
        dl.push(DrawCommand::Circle {
            center: Point::new(ox + dx * u, oy + dy * u),
            radius: dot_r,
            color,
        });
    }
    let swatch_r: f32 = (2.15 * u).max(1.5);
    dl.push(DrawCommand::Circle {
        center: Point::new(ox + 9.2 * u, oy + 15.2 * u),
        radius: swatch_r,
        color: accent,
    });
}

/// Draws a precision Lucide / SF-Symbols style hollow Sun vector icon on a normalized 24×24 optical box.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_sun_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let (ox, oy, u, sw): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * u;
    let cy: f32 = oy + 12.0 * u;
    let r: f32 = 4.2 * u;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(sw, color),
    });
    let r_in: f32 = 7.0 * u;
    let r_out: f32 = 9.4 * u;
    for i in 0..8usize {
        let angle: f32 = (i as f32) * (TAU / 8.0);
        let cos_a: f32 = angle.cos();
        let sin_a: f32 = angle.sin();
        docs_rounded_stroke(
            dl,
            Point::new(cx + cos_a * r_in, cy + sin_a * r_in),
            Point::new(cx + cos_a * r_out, cy + sin_a * r_out),
            color,
            sw,
        );
    }
}

/// Draws a smooth analytical Lucide `MoonStar` crescent + upper-right 4-point sparkle vector icon on a 24×24 optical box.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_moon_star_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let (ox, oy, u, sw): (f32, f32, f32, f32) = docs_icon_basis(bounds);
    let ocx: f32 = ox + 11.4 * u;
    let ocy: f32 = oy + 12.6 * u;
    let orad: f32 = 8.4 * u;
    let outer_start: f32 = -1.78;
    let outer_end: f32 = 0.42;
    let steps: usize = 20;
    let mut prev: Point = Point::new(
        ocx + outer_start.cos() * orad,
        ocy + outer_start.sin() * orad,
    );
    for s in 1..=steps {
        let t: f32 = (s as f32) / (steps as f32);
        let a: f32 = outer_start - t * (TAU - (outer_end - outer_start));
        let cur: Point = Point::new(ocx + a.cos() * orad, ocy + a.sin() * orad);
        dl.push(DrawCommand::Line {
            from: prev,
            to: cur,
            color,
            width: sw,
        });
        prev = cur;
    }
    let p_end: Point = prev;
    let p_start: Point = Point::new(
        ocx + outer_start.cos() * orad,
        ocy + outer_start.sin() * orad,
    );
    let icx: f32 = ox + 15.6 * u;
    let icy: f32 = oy + 8.6 * u;
    let irad: f32 = 6.2 * u;
    let a0: f32 = (p_end.get_y() - icy).atan2(p_end.get_x() - icx);
    let a1: f32 = (p_start.get_y() - icy).atan2(p_start.get_x() - icx);
    let mut delta: f32 = a1 - a0;
    if delta < 0.0 {
        delta += TAU;
    }
    if delta > PI {
        delta -= TAU;
    }
    let mut inner_prev: Point = p_end;
    let inner_steps: usize = 14;
    for s in 1..=inner_steps {
        let t: f32 = (s as f32) / (inner_steps as f32);
        let a: f32 = a0 + t * delta;
        let cur: Point = Point::new(icx + a.cos() * irad, icy + a.sin() * irad);
        dl.push(DrawCommand::Line {
            from: inner_prev,
            to: cur,
            color,
            width: sw,
        });
        inner_prev = cur;
    }
    let sx: f32 = ox + 18.4 * u;
    let sy: f32 = oy + 5.6 * u;
    let s_arm: f32 = 2.4 * u;
    let s_sw: f32 = (1.35 * u).clamp(1.0, 1.8);
    docs_rounded_stroke(
        dl,
        Point::new(sx - s_arm, sy),
        Point::new(sx + s_arm, sy),
        color,
        s_sw,
    );
    docs_rounded_stroke(
        dl,
        Point::new(sx, sy - s_arm),
        Point::new(sx, sy + s_arm),
        color,
        s_sw,
    );
}

/// Draws a sleek disclosure chevron (`>` when collapsed, `v` when expanded) for catalog and TOC tree rows.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Stroke color.
/// - `bool` - `true` for expanded downward chevron, `false` for collapsed rightward chevron.
fn draw_docs_tree_chevron(bounds: Rect, dl: &mut DisplayList, color: Color, expanded: bool) {
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let sw: f32 = 1.5;
    if expanded {
        docs_rounded_stroke(
            dl,
            Point::new(cx - 3.5, cy - 1.8),
            Point::new(cx, cy + 2.2),
            color,
            sw,
        );
        docs_rounded_stroke(
            dl,
            Point::new(cx, cy + 2.2),
            Point::new(cx + 3.5, cy - 1.8),
            color,
            sw,
        );
    } else {
        docs_rounded_stroke(
            dl,
            Point::new(cx - 1.8, cy - 3.5),
            Point::new(cx + 2.2, cy),
            color,
            sw,
        );
        docs_rounded_stroke(
            dl,
            Point::new(cx + 2.2, cy),
            Point::new(cx - 1.8, cy + 3.5),
            color,
            sw,
        );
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
pub fn build_docs_footer_segments(site: &DocSite) -> Vec<(String, String, bool, String, String)> {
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
pub fn mount_docs_footer(site: &DocSite, tokens: ThemeTokens) -> NodeId {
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
    let p: ThemePalette = tokens.get_palette();
    let asset_base: String = asset_base_for_locale_prefix(site.get_locale_prefix().as_str());
    let segments: Vec<(String, String, bool, String, String)> = build_docs_footer_segments(site);
    let mut row_children: Vec<NodeId> = Vec::with_capacity(segments.len().saturating_mul(2));
    for (idx, (label, target_url, _, icon_url, alt_txt)) in segments.into_iter().enumerate() {
        if idx > 0 {
            row_children.push(view! {
                text {
                    style: {
                        font_size: 12.0
                        color: p.get_muted_foreground()
                        text_align: TextAlign::Center
                    }
                    { DOCS_FOOTER_SEP }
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
                resolve_markdown_asset_url(icon_url.as_str(), asset_base.as_str());
            if let Some(buf) = cached_network_image(&resolved_icon) {
                let ctx: Context = current_context();
                Some(ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let mut st: Style = Style::default();
                        st.get_mut_layout()
                            .set_width(Length::Px(14.0))
                            .set_height(Length::Px(14.0))
                            .set_flex_shrink(0.0);
                        tree.create_image(buf, st)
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
        let on_click_seg = move |_: &UiEvent| {
            if !click_url.is_empty() {
                if let Some(sig) = opened_url_sig {
                    let _: bool = sig.set_if_changed(click_url.clone());
                }
                #[cfg(target_arch = "wasm32")]
                open_browser_url(&click_url, true);
            }
        };
        let text_color: Color = p.get_muted_foreground();
        row_children.push(view! {
            row {
                style: {
                    align: AlignItems::Center
                    justify: JustifyContent::Center
                    gap: SPACE_XS
                    cursor: CursorIcon::Pointer
                }
                role: A11yRole::Link
                a11y_label: a11y_txt
                on_click: on_click_seg
                if let Some(ic) = icon_node_opt {
                    { ic }
                }
                text {
                    style: {
                        font_size: 12.0
                        font_weight: FontWeight::Normal
                        color: text_color
                        text_align: TextAlign::Center
                        selectable: true
                    }
                    { label }
                }
            }
        });
    }
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                align: AlignItems::Center
                gap: SPACE_SM
                padding: Edges::new(SPACE_MD, SPACE_MD, SPACE_SM, SPACE_MD)
            }
            EuvDivider {
                tokens: tokens
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    flex_wrap: FlexWrap::Wrap
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    gap: DOCS_FOOTER_SEP_GAP
                    padding: Edges::symmetric(0.0, SPACE_SM)
                }
                ..row_children
            }
        }
    }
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
    let p: ThemePalette = tokens.get_palette();
    let hero_title: String = page
        .try_get_hero_text()
        .clone()
        .filter(|s: &String| !s.trim().is_empty())
        .unwrap_or_else(|| page.get_title().clone());
    let hero_sub: String = if !page.get_summary().trim().is_empty() {
        page.get_summary().clone()
    } else {
        state.get_site().get_tagline().clone()
    };
    let action_buttons: Vec<NodeId> = page
        .get_actions()
        .iter()
        .map(|act: &DocHomeAction| {
            let link_url: String = act.get_link().clone();
            let site_c: Rc<DocSite> = Rc::clone(state.get_site());
            let route_sig: Signal<String> = state.get_active_route();
            let toc_sig: Signal<String> = state.get_active_toc_slug();
            let on_act = move |_: &UiEvent| {
                navigate_doc_href(&link_url, &site_c, route_sig, toc_sig);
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
    let stat_cards: Vec<NodeId> = page
        .get_stats()
        .iter()
        .map(|st: &DocHomeStat| {
            let label_str: String = if st.get_icon().is_empty() {
                st.get_label().clone()
            } else {
                format!("{} {}", st.get_icon(), st.get_label())
            };
            view! {
                EuvStatCard {
                    label: label_str
                    value: st.get_value().clone()
                    caption: String::new()
                    tokens: tokens
                }
            }
        })
        .collect();
    let feature_cards: Vec<NodeId> = page
        .get_features()
        .iter()
        .map(|feat: &DocHomeFeature| {
            let link_url: String = feat.get_link().trim().to_string();
            let has_link: bool = !link_url.is_empty();
            let opened_sig: Signal<String> = state.get_last_opened_url();
            let feat_title: String = feat.get_title().clone();
            let card_hov: Signal<bool> = Signal::new(false);
            let on_feat_enter = move |_: &UiEvent| {
                if has_link {
                    let _: bool = card_hov.set_if_changed(true);
                }
            };
            let on_feat_leave = move |_: &UiEvent| {
                let _: bool = card_hov.set_if_changed(false);
            };
            let on_open_feat = move |_: &UiEvent| {
                if !has_link {
                    return;
                }
                let _: bool = opened_sig.set_if_changed(link_url.clone());
                #[cfg(target_arch = "wasm32")]
                open_browser_url(&link_url, true);
            };
            let feat_wrap_style = move || -> Style {
                let tok: ThemeTokens = use_live_tokens(tokens);
                let lp: ThemePalette = tok.get_palette();
                let lg: ThemeGeometry = tok.get_geometry();
                let hovered: bool = has_link && card_hov.get();
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .radius(lg.get_radius_lg())
                    .border(
                        if hovered { 1.0 } else { 0.0 },
                        if hovered {
                            lp.get_primary()
                        } else {
                            COLOR_TRANSPARENT
                        },
                    )
                    .overflow(Overflow::Hidden)
                    .cursor(if has_link {
                        CursorIcon::Pointer
                    } else {
                        CursorIcon::Default
                    })
            };
            view! {
                column {
                    bind_style: feat_wrap_style
                    role: if has_link { A11yRole::Link } else { A11yRole::Group }
                    a11y_label: feat_title.clone()
                    on_click: on_open_feat
                    on_pointer_enter: on_feat_enter
                    on_pointer_leave: on_feat_leave
                    EuvCard {
                        title: feat_title
                        tokens: tokens
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 13.0
                                color: p.get_muted_foreground()
                                selectable: true
                            }
                            { feat.get_details().clone() }
                        }
                    }
                }
            }
        })
        .collect();
    let site_for_link: Rc<DocSite> = Rc::clone(state.get_site());
    let route_for_link: Signal<String> = state.get_active_route();
    let toc_for_link: Signal<String> = state.get_active_toc_slug();
    let asset_base: String = state.asset_base();
    let md_body: NodeId = if !page.get_markdown_body().trim().is_empty() {
        EuvMarkdown::new(page.get_markdown_body().clone(), tokens)
            .style(style! {
                text_select: TextSelectMode::SelectAndCopy
            })
            .asset_base(asset_base)
            .on_link(move |url: &str| {
                navigate_doc_href(url, &site_for_link, route_for_link, toc_for_link);
            })
            .mount()
    } else {
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                }
            }
        }
    };
    let catalog_node: NodeId = mount_docs_catalog(state, tokens);
    let (prev_opt, next_opt): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route(page.get_route());
    let pager_route: Signal<String> = state.get_active_route();
    let pager_node: NodeId = EuvDocPager::new(prev_opt, next_opt, pager_route, tokens)
        .prev_label(state.get_site().resolved_prev_label())
        .next_label(state.get_site().resolved_next_label())
        .mount();
    let footer_node: NodeId = mount_docs_footer(state.get_site(), tokens);
    let mut action_row: EuvActionRow = EuvActionRow::new();
    for btn in action_buttons.into_iter() {
        action_row = action_row.child(btn);
    }
    let action_bar: NodeId = action_row.mount();
    let mut stat_grid_builder: EuvStatGrid = EuvStatGrid::new();
    for card in stat_cards.into_iter() {
        stat_grid_builder = stat_grid_builder.card(card);
    }
    let stat_grid: NodeId = stat_grid_builder.mount();
    let hero_brand_logo: ImageBuffer = euv_brand_logo_image();
    let g: ThemeGeometry = tokens.get_geometry();
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_LG
            }
            EuvCard {
                title: String::new()
                tokens: tokens
                row {
                    style: {
                        width: Length::Percent(100.0)
                        align: AlignItems::Center
                        gap: SPACE_MD
                    }
                    row {
                        style: {
                            width: Length::Px(44.0)
                            height: Length::Px(44.0)
                            flex_shrink: 0.0
                            radius: g.get_radius_md()
                            background: p.get_background()
                            border: (g.get_border_width(), p.get_border())
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            overflow: Overflow::Hidden
                        }
                        image {
                            source: hero_brand_logo
                            style: {
                                width: Length::Px(40.0)
                                height: Length::Px(40.0)
                            }
                        }
                    }
                    column {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            gap: SPACE_XS
                        }
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 20.0
                                font_weight: FontWeight::SemiBold
                                color: p.get_foreground()
                            }
                            { hero_title }
                        }
                        if !hero_sub.trim().is_empty() {
                            text {
                                style: {
                                    width: Length::Percent(100.0)
                                    font_size: 13.5
                                    font_weight: FontWeight::Normal
                                    color: p.get_muted_foreground()
                                }
                                { hero_sub }
                            }
                        }
                    }
                }
                if !page.get_actions().is_empty() {
                    { action_bar }
                }
            }
            if !page.get_stats().is_empty() {
                { stat_grid }
            }
            if !feature_cards.is_empty() {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_SM
                    }
                    EuvHeader {
                        title: DOCS_HOME_FEATURES_TITLE.to_string()
                        subtitle: String::new()
                        tokens: tokens
                    }
                    grid {
                        style: {
                            columns: 2
                            width: Length::Percent(100.0)
                            gap: SPACE_SM
                        }
                        ..feature_cards
                    }
                }
            }
            { md_body }
            { catalog_node }
            { pager_node }
            { footer_node }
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
        if let Some(n) = tree.get_node(pid) {
            if matches!(n.get_kind(), NodeKind::ScrollView) {
                return Some(pid);
            }
            cur = n.parent_id();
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

/// Locates a rendered heading text node matching `target_title` inside `body_root` and scrolls its enclosing `ScrollView` directly to it.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene graph.
/// - `NodeId` - Mounted document body root.
/// - `&str` - Heading display title to scroll into view.
fn scroll_doc_to_heading(tree: &mut SceneTree, body_root: NodeId, target_title: &str) {
    let needle: String = target_title.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return;
    }
    let Some(scroll_id) = find_enclosing_scroll_view(tree, body_root) else {
        return;
    };
    let mut matched_node: Option<NodeId> = None;
    let mut stack: Vec<NodeId> = vec![body_root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        if let NodeKind::Text(txt) = node.get_kind()
            && txt.trim().to_ascii_lowercase() == needle
            && node.style_ref().get_text().get_font_size() >= 15.0
        {
            matched_node = Some(nid);
            break;
        }
        let children: Vec<NodeId> = tree.children_vec(nid);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    let Some(heading_id) = matched_node else {
        return;
    };
    let Some(scroll_bounds) = tree.node_screen_bounds(scroll_id) else {
        return;
    };
    let Some(heading_bounds) = tree.node_screen_bounds(heading_id) else {
        return;
    };
    let cur_scroll: Point = tree
        .get_node(scroll_id)
        .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
        .unwrap_or_default();
    let target_y: f32 =
        (cur_scroll.get_y() + (heading_bounds.get_y() - scroll_bounds.get_y()) - 16.0).max(0.0);
    tree.set_scroll_offset(scroll_id, Point::new(cur_scroll.get_x(), target_y));
    tree.mark_dirty(scroll_id, DIRTY_PAINT);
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
    let view_h: f32 = scroll_rect.get_height();
    let item_h: f32 = target_rect.get_height();
    if view_h < 2.0 || item_h < 1.0 {
        return false;
    }
    let (cur_off, content_h): (Point, f32) = match tree.get_node(scroll_id) {
        Some(n) => (
            n.get_layout_box().get_scroll_offset(),
            n.get_layout_box().get_content_size().get_height(),
        ),
        None => return false,
    };
    let max_scroll: f32 = (content_h - view_h).max(0.0);
    if max_scroll <= 0.5 {
        return true;
    }
    let eff_margin: f32 = margin.min((view_h - item_h).max(0.0) * 0.4);
    let safe_top: f32 = scroll_rect.get_y() + eff_margin;
    let safe_bottom: f32 = scroll_rect.get_y() + view_h - eff_margin;
    let item_top: f32 = target_rect.get_y();
    let item_bottom: f32 = item_top + item_h;
    if item_top >= safe_top && item_bottom <= safe_bottom {
        return true;
    }
    let rel_top: f32 = cur_off.get_y() + (item_top - scroll_rect.get_y());
    let centered: f32 = (rel_top - (view_h - item_h) * 0.5).clamp(0.0, max_scroll);
    if (centered - cur_off.get_y()).abs() > 0.5 {
        tree.set_scroll_offset(scroll_id, Point::new(cur_off.get_x(), centered));
        tree.mark_dirty(scroll_id, DIRTY_PAINT);
    }
    true
}

/// Computes the currently active TOC heading slug matching the live scroll position of `body_root` inside `scroll_id`.
///
/// # Arguments
///
/// - `&SceneTree` - Laid-out scene graph.
/// - `NodeId` - Mounted document Markdown body root handle.
/// - `NodeId` - Enclosing page `NodeKind::ScrollView` handle.
/// - `&[DocTocItem]` - Ordered page table-of-contents heading descriptors.
///
/// # Returns
///
/// - `Option<String>` - Active heading slug closest to the reading viewport top.
fn compute_active_toc_slug_for_scroll(
    tree: &SceneTree,
    body_root: NodeId,
    scroll_id: NodeId,
    toc_items: &[DocTocItem],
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
    let (cur_y, content_h): (f32, f32) = tree
        .get_node(scroll_id)
        .map(|n: &SceneNode| {
            (
                n.get_layout_box().get_scroll_offset().get_y().max(0.0),
                n.get_layout_box().get_content_size().get_height(),
            )
        })
        .unwrap_or((0.0, 0.0));
    let max_scroll: f32 = (content_h - scroll_rect.get_height()).max(0.0);
    if max_scroll > 8.0 && cur_y >= max_scroll - 12.0 {
        return toc_items
            .last()
            .map(|it: &DocTocItem| it.get_slug().clone());
    }
    let mut rendered_headings: Vec<(String, f32)> = Vec::new();
    let mut stack: Vec<NodeId> = vec![body_root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        if let NodeKind::Text(txt) = node.get_kind()
            && node.style_ref().get_text().get_font_size() >= 15.0
            && let Some(bounds) = tree.node_screen_bounds(nid)
            && bounds.get_height() > 1.0
        {
            rendered_headings.push((txt.trim().to_ascii_lowercase(), bounds.get_y()));
        }
        let children: Vec<NodeId> = tree.children_vec(nid);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    let threshold_y: f32 = scroll_rect.get_y() + 84.0;
    let mut search_from: usize = 0;
    let mut active: Option<String> = None;
    for item in toc_items.iter() {
        let needle: String = item.get_title().trim().to_ascii_lowercase();
        let mut matched_y: Option<f32> = None;
        for (idx, (txt, y)) in rendered_headings.iter().enumerate().skip(search_from) {
            if txt == &needle {
                matched_y = Some(*y);
                search_from = idx + 1;
                break;
            }
        }
        if let Some(hy) = matched_y
            && hy <= threshold_y
        {
            active = Some(item.get_slug().clone());
        }
    }
    active.or_else(|| {
        toc_items
            .first()
            .map(|it: &DocTocItem| it.get_slug().clone())
    })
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
                let already: bool = hooked
                    .try_borrow()
                    .ok()
                    .map(|list: Ref<'_, Vec<NodeId>>| list.contains(&kid))
                    .unwrap_or(false);
                if already {
                    continue;
                }
                let is_scroll: bool = tree
                    .get_node(kid)
                    .map(|n: &SceneNode| matches!(n.get_kind(), NodeKind::ScrollView))
                    .unwrap_or(false);
                if !is_scroll {
                    continue;
                }
                if let Some(wn) = tree.get_node_mut(kid) {
                    let prev_handler: Option<UiEventHandler> = wn
                        .get_handlers()
                        .handler_for(&UiEventKind::Scroll(Point::default()));
                    let wrapped: UiEventHandler = Rc::new(RefCell::new(move |ev: &UiEvent| {
                        if let Some(prev) = prev_handler.as_ref()
                            && let Ok(mut f) = prev.try_borrow_mut()
                        {
                            f(ev);
                        }
                        let _: bool = scroll_tick.update(|v: &mut u64| *v = v.wrapping_add(1));
                    }));
                    wn.get_mut_handlers().set_on_scroll(Some(wrapped));
                    if let Ok(mut list) = hooked.try_borrow_mut() {
                        list.push(kid);
                    }
                }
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
    let _: bool = state
        .get_scroll_tick()
        .update(|v: &mut u64| *v = v.wrapping_add(1));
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
        let tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let is_active: bool = active_slug.get() == slug_for_style;
        let is_hov: bool = hovered_sig.get();
        let bg: Color = if is_active {
            lp.surface(SurfaceRole::Accent).get_bg()
        } else if is_hov {
            lp.get_muted()
        } else {
            COLOR_TRANSPARENT
        };
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .align(AlignItems::Center)
            .gap(SPACE_XS)
            .padding(Edges::symmetric(5.0, SPACE_SM))
            .background(bg)
            .radius(lg.get_radius_sm())
            .overflow(Overflow::Hidden)
            .cursor(CursorIcon::Pointer)
    };
    let slug_for_bar: String = slug_owned.clone();
    let bar_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        let is_active: bool = active_slug.get() == slug_for_bar;
        Style::default()
            .width(Length::Px(2.0))
            .height(Length::Px(14.0))
            .flex_shrink(0.0)
            .radius(RADIUS_PILL)
            .background(if is_active {
                lp.get_primary()
            } else {
                COLOR_TRANSPARENT
            })
    };
    let slug_for_txt: String = slug_owned.clone();
    let txt_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        let is_active: bool = active_slug.get() == slug_for_txt;
        let fg: Color = if is_active {
            lp.get_primary()
        } else if depth == 0 {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        Style::default()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_width(Length::Px(0.0))
            .font_size(if depth == 0 { 12.5 } else { 12.0 })
            .font_weight(if is_active {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            })
            .color(fg)
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let slug_for_click: String = slug_owned.clone();
    let title_for_click: String = title_owned.clone();
    let pick_cb: DocTocPickCallback = Rc::clone(&on_pick);
    let on_row_click = move |_: &UiEvent| {
        let _: bool = active_slug.set_if_changed(slug_for_click.clone());
        pick_cb(&slug_for_click, &title_for_click);
    };
    let on_row_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_row_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
    };
    let on_toggle_branch = move |_: &UiEvent| {
        let _: bool = expanded_sig.update(|v: &mut bool| *v = !*v);
    };
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_tree_chevron(
            bounds,
            dl,
            lp.get_muted_foreground(),
            expanded_sig.get_untracked(),
        );
    };
    let mut row_node: NodeId = NodeId::default();
    let mut chev_canvas: NodeId = NodeId::default();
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
    let child_wrap_style = move || -> Style {
        let is_open: bool = expanded_sig.get();
        Style::default()
            .row()
            .display(if is_open {
                Display::Flex
            } else {
                Display::None
            })
            .width(Length::Percent(100.0))
            .padding(Edges::new(2.0, 0.0, 2.0, 8.0))
            .gap(SPACE_SM)
            .align(AlignItems::Stretch)
    };
    let guide_line_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .width(Length::Px(1.0))
            .flex_shrink(0.0)
            .background(lp.get_border())
    };
    let branch: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: 1.0
            }
            row {
                node_ref: row_node
                bind_style: row_style
                role: A11yRole::Link
                a11y_label: title_owned.clone()
                on_click: on_row_click
                on_pointer_enter: on_row_enter
                on_pointer_leave: on_row_leave
                view {
                    bind_style: bar_style
                }
                text {
                    bind_style: txt_style
                    { title_owned }
                }
                if has_children {
                    row {
                        style: {
                            width: Length::Px(18.0)
                            height: Length::Px(18.0)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            cursor: CursorIcon::Pointer
                            stop_event_propagation: true
                        }
                        on_click: on_toggle_branch
                        canvas {
                            node_ref: chev_canvas
                            style: {
                                width: Length::Px(10.0)
                                height: Length::Px(10.0)
                            }
                            painter: paint_chev
                        }
                    }
                }
            }
            if has_children {
                row {
                    bind_style: child_wrap_style
                    view {
                        bind_style: guide_line_style
                    }
                    column {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            gap: 1.0
                        }
                        ..child_nodes
                    }
                }
            }
        }
    };
    if let Some(reg) = row_registry
        && let Ok(mut map) = reg.try_borrow_mut()
    {
        let _: Option<NodeId> = map.insert(slug_owned, row_node);
    }
    if has_children {
        let ctx: Context = current_context();
        let sc: SceneHandle = ctx.get_scene().clone();
        let (chev_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let _: bool = expanded_sig.get();
                let _: ThemeTokens = use_live_tokens(tokens);
                sc.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(chev_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(branch, chev_scope);
            },
            (),
        );
    }
    branch
}

/// Mounts the tree-structured document TOC widget (`On This Page` / `本页目录`) with nested heading branches and optional collapsible header for compact viewports.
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
    let branches: Vec<NodeId> = roots
        .iter()
        .map(|node: &DocTocTreeNode| {
            mount_docs_toc_tree_branch(
                node,
                0,
                active_slug,
                Rc::clone(&on_pick),
                row_registry,
                tokens,
            )
        })
        .collect();
    let title_owned: String = title.to_string();
    let open_sig: Signal<bool> = Signal::new(!collapsible_card);
    let container_style = move || -> Style {
        let tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let card_s: SurfaceColors = lp.surface(SurfaceRole::Card);
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .padding(Edges::all(SPACE_MD))
            .gap(SPACE_XS)
            .background(card_s.get_bg())
            .border(lg.get_border_width(), card_s.get_border())
            .radius(lg.get_radius_md())
            .overflow(Overflow::Hidden)
    };
    let header_txt_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_width(Length::Px(0.0))
            .font_size(12.0)
            .font_weight(FontWeight::Medium)
            .color(lp.get_foreground())
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let body_style = move || -> Style {
        let is_open: bool = open_sig.get();
        Style::default()
            .column()
            .display(if is_open {
                Display::Flex
            } else {
                Display::None
            })
            .width(Length::Percent(100.0))
            .gap(2.0)
    };
    let on_toggle_card = move |_: &UiEvent| {
        if collapsible_card {
            let _: bool = open_sig.update(|v: &mut bool| *v = !*v);
        }
    };
    let paint_hdr_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_tree_chevron(
            bounds,
            dl,
            lp.get_muted_foreground(),
            open_sig.get_untracked(),
        );
    };
    let mut hdr_chev: NodeId = NodeId::default();
    let toc_node: NodeId = view! {
        column {
            bind_style: container_style
            role: A11yRole::Navigation
            a11y_label: title_owned.clone()
            row {
                style: {
                    width: Length::Percent(100.0)
                    align: AlignItems::Center
                    justify: JustifyContent::SpaceBetween
                    gap: SPACE_XS
                    cursor: if collapsible_card { CursorIcon::Pointer } else { CursorIcon::Default }
                }
                on_click: on_toggle_card
                text {
                    bind_style: header_txt_style
                    { title_owned }
                }
                if collapsible_card {
                    canvas {
                        node_ref: hdr_chev
                        style: {
                            width: Length::Px(12.0)
                            height: Length::Px(12.0)
                            flex_shrink: 0.0
                        }
                        painter: paint_hdr_chev
                    }
                }
            }
            column {
                bind_style: body_style
                ..branches
            }
        }
    };
    if collapsible_card {
        let ctx: Context = current_context();
        let sc: SceneHandle = ctx.get_scene().clone();
        let (hdr_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let _: bool = open_sig.get();
                let _: ThemeTokens = use_live_tokens(tokens);
                sc.with_write(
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
    let is_zh: bool = state
        .get_site()
        .resolved_lang()
        .to_ascii_lowercase()
        .starts_with(DOCS_LANG_PREFIX_ZH);
    let title_str: String = format!(
        "{} · {}",
        if is_zh {
            DOCS_LOCK_TITLE_ZH
        } else {
            DOCS_LOCK_TITLE_EN
        },
        page.get_title()
    );
    let desc_str: &str = if is_zh {
        DOCS_LOCK_DESC_ZH
    } else {
        DOCS_LOCK_DESC_EN
    };
    let placeholder_str: &str = if is_zh {
        DOCS_LOCK_PLACEHOLDER_ZH
    } else {
        DOCS_LOCK_PLACEHOLDER_EN
    };
    let btn_str: &str = if is_zh {
        DOCS_LOCK_BTN_ZH
    } else {
        DOCS_LOCK_BTN_EN
    };
    let err_str: &str = if is_zh {
        DOCS_LOCK_ERR_ZH
    } else {
        DOCS_LOCK_ERR_EN
    };
    let input_sig: Signal<String> = Signal::new(String::new());
    let wrong_sig: Signal<bool> = Signal::new(false);
    let secret_owned: String = secret.to_string();
    let st_unlock: DocsViewerState = state.clone();
    let on_unlock = move |_: &UiEvent| {
        let attempt: String = input_sig.get_untracked();
        if st_unlock.try_unlock_password(&secret_owned, &attempt) {
            let _: bool = wrong_sig.set_if_changed(false);
        } else {
            let _: bool = wrong_sig.set_if_changed(true);
        }
    };
    let err_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .display(if wrong_sig.get() {
                Display::Flex
            } else {
                Display::None
            })
            .width(Length::Percent(100.0))
            .font_size(12.0)
            .color(lp.get_destructive())
    };
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                align: AlignItems::Center
                padding: Edges::symmetric(SPACE_2XL, SPACE_MD)
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    max_width: Length::Px(420.0)
                }
                EuvCard {
                    title: title_str
                    subtitle: desc_str
                    tokens: tokens
                    EuvInput {
                        value: input_sig
                        placeholder: placeholder_str.to_string()
                        tokens: tokens
                    }
                    text {
                        bind_style: err_style
                        { err_str }
                    }
                    EuvButton {
                        label: btn_str.to_string()
                        variant: EuvButtonVariant::Primary
                        tokens: tokens
                        on_click: on_unlock
                    }
                }
            }
        }
    }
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
pub fn mount_doc_page_with_context(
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
        let unlocked_sig: Signal<Vec<String>> = state.get_unlocked_passwords();
        let build_gated = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = live_tokens_untracked(tokens);
            let unlocked: bool = unlocked_sig
                .get()
                .iter()
                .any(|s: &String| s.as_str() == secret_owned.as_str());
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
        return view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                }
                bind_children: build_gated
            }
        };
    }
    mount_unlocked_doc_article(page, state, tokens)
}

/// Renders the unlocked documentation article layout with sticky right-hand tree TOC (`>= 1024px`) and collapsible inline tree TOC (`< 1024px`).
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
    let breadcrumb_segments: Vec<String> = vec![
        state.get_site().get_title().clone(),
        page.get_section().clone(),
        page.get_title().clone(),
    ];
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
    let meta_node: NodeId = meta_bar.mount();
    let show_subtitle: bool = {
        let sum: &str = page.get_summary().trim();
        !sum.is_empty() && !sum.eq_ignore_ascii_case(page.get_title().trim())
    };
    let subtitle_str: String = if show_subtitle {
        page.get_summary().clone()
    } else {
        String::new()
    };
    let site_for_link: Rc<DocSite> = Rc::clone(state.get_site());
    let route_for_link: Signal<String> = state.get_active_route();
    let toc_for_link: Signal<String> = state.get_active_toc_slug();
    let asset_base: String = state.asset_base();
    let body_node: NodeId = if !page.get_markdown_body().trim().is_empty() {
        EuvMarkdown::new(page.get_markdown_body().clone(), tokens)
            .style(style! {
                text_select: TextSelectMode::SelectAndCopy
            })
            .asset_base(asset_base.clone())
            .on_link(move |url: &str| {
                navigate_doc_href(url, &site_for_link, route_for_link, toc_for_link);
            })
            .mount()
    } else {
        mount_fallback_doc_blocks(page, &asset_base, tokens)
    };
    let (prev_opt, next_opt): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route(page.get_route());
    let pager_route: Signal<String> = state.get_active_route();
    let pager_node: NodeId = EuvDocPager::new(prev_opt, next_opt, pager_route, tokens)
        .prev_label(state.get_site().resolved_prev_label())
        .next_label(state.get_site().resolved_next_label())
        .mount();
    let footer_node: NodeId = mount_docs_footer_with_recorder(
        state.get_site(),
        tokens,
        Some(state.get_last_opened_url()),
    );
    let has_toc: bool = !page.get_toc().is_empty();
    let doc_main_col: NodeId = view! {
        column {
            style: {
                flex_grow: 1.0
                flex_shrink: 1.0
                min_width: Length::Px(0.0)
                width: if has_toc { Length::Auto } else { Length::Percent(100.0) }
                gap: SPACE_MD
            }
            EuvBreadcrumb {
                segments: breadcrumb_segments
                tokens: tokens
            }
            { meta_node }
            EuvHeader {
                title: page.get_title().clone()
                subtitle: subtitle_str
                tokens: tokens
            }
            { body_node }
            EuvDivider {
                tokens: tokens
            }
            { pager_node }
            { footer_node }
        }
    };
    if !has_toc {
        return doc_main_col;
    }
    let ctx: Context = current_context();
    let toc_slug_sig: Signal<String> = state.get_active_toc_slug();
    let scroll_tick_sig: Signal<u64> = state.get_scroll_tick();
    let active_route_sig: Signal<String> = state.get_active_route();
    let pending_anchor_sig: Signal<Option<String>> = state.get_pending_anchor_scroll();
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
    let on_toc_pick: DocTocPickCallback = Rc::new(move |slug: &str, title_txt: &str| {
        let _: bool = toc_slug_sig.set_if_changed(slug.to_string());
        scene_jump.with_write(
            |tree: &mut SceneTree| {
                scroll_doc_to_heading(tree, body_node, title_txt);
            },
            (),
        );
        let _: bool = scroll_tick_sig.update(|v: &mut u64| *v = v.wrapping_add(1));
    });
    let right_toc_widget: NodeId = mount_docs_tree_toc(
        page.get_toc(),
        toc_title,
        toc_slug_sig,
        Rc::clone(&on_toc_pick),
        Some(&toc_row_nodes),
        tokens,
        false,
    );
    let inline_toc_widget: NodeId = mount_docs_tree_toc(
        page.get_toc(),
        toc_title,
        toc_slug_sig,
        on_toc_pick,
        None,
        tokens,
        true,
    );
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_vp: Size = vp_sig.get_untracked();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let init_wide: bool = init_vp.get_width() >= DOCS_WIDE_TOC_BREAKPOINT;
    let init_toc_max_h: f32 = (init_vp.get_height()
        - SHELL_DESKTOP_HEADER_HEIGHT
        - init_safe.get_top().max(0.0)
        - init_safe.get_bottom().max(0.0)
        - 32.0)
        .max(200.0);
    let mut wide_row_node: NodeId = NodeId::default();
    let mut inline_toc_host: NodeId = NodeId::default();
    let mut right_toc_host: NodeId = NodeId::default();
    let mut right_toc_scroll: NodeId = NodeId::default();
    let layout_root: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
            column {
                node_ref: inline_toc_host
                style: {
                    width: Length::Percent(100.0)
                    display: if init_wide { Display::None } else { Display::Flex }
                }
                { inline_toc_widget }
            }
            row {
                node_ref: wide_row_node
                style: {
                    width: Length::Percent(100.0)
                    align: AlignItems::Start
                    gap: SPACE_LG
                }
                { doc_main_col }
                column {
                    node_ref: right_toc_host
                    style: {
                        width: Length::Px(DOCS_RIGHT_TOC_WIDTH)
                        flex_shrink: 0.0
                        display: if init_wide { Display::Flex } else { Display::None }
                    }
                    scroll {
                        node_ref: right_toc_scroll
                        style: {
                            Style::default().column()
                            width: Length::Percent(100.0)
                            max_height: Length::Px(init_toc_max_h)
                            overflow: Overflow::Scroll
                        }
                        { right_toc_widget }
                    }
                }
            }
        }
    };
    let scene_toc: SceneHandle = ctx.get_scene().clone();
    let scene_sticky: SceneHandle = ctx.get_scene().clone();
    let route_for_entry: String = page_route_owned.clone();
    let toc_items_for_entry: Vec<DocTocItem> = toc_items_owned.clone();
    let row_nodes_for_spy: Rc<RefCell<HashMap<String, NodeId>>> = Rc::clone(&toc_row_nodes);
    let (toc_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let vp: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let is_wide: bool = vp.get_width() >= DOCS_WIDE_TOC_BREAKPOINT;
            let max_h: f32 = (vp.get_height()
                - SHELL_DESKTOP_HEADER_HEIGHT
                - safe.get_top().max(0.0)
                - safe.get_bottom().max(0.0)
                - 32.0)
                .max(200.0);
            scene_toc.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_mask: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(n) = tree.get_node_mut(right_toc_host) {
                        n.get_mut_style().get_mut_layout().set_display(if is_wide {
                            Display::Flex
                        } else {
                            Display::None
                        });
                        if !is_wide {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                        }
                        tree.mark_dirty(right_toc_host, dirty_mask);
                    }
                    if let Some(n) = tree.get_node_mut(right_toc_scroll) {
                        n.get_mut_style()
                            .get_mut_layout()
                            .set_max_height(Length::Px(max_h));
                        tree.mark_dirty(right_toc_scroll, dirty_mask);
                    }
                    if let Some(n) = tree.get_node_mut(inline_toc_host) {
                        n.get_mut_style().get_mut_layout().set_display(if is_wide {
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
        Effect::new(move || {
            let _: u64 = scroll_tick_sig.get();
            let _: Size = vp_sig.get();
            let cur_r: String = active_route_sig.get();
            let pending_anchor: Option<String> = pending_anchor_sig.get();
            if cur_r != page_route_owned {
                return;
            }
            let mut next_slug: Option<String> = None;
            let mut consumed_anchor: bool = false;
            scene_sticky.with_write(
                |tree: &mut SceneTree| {
                    let Some(scroll_id) = find_enclosing_scroll_view(tree, layout_root) else {
                        return;
                    };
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
                        scroll_doc_to_heading(tree, body_node, matched.get_title());
                        next_slug = Some(matched.get_slug().clone());
                        consumed_anchor = true;
                    }
                    let is_wide: bool =
                        tree.get_node(right_toc_host).is_some_and(|n: &SceneNode| {
                            n.style_ref().get_layout().get_display() != Display::None
                        });
                    if is_wide {
                        let avail_h: f32 = (scroll_rect.get_height() - 32.0).max(200.0);
                        if let Some(sn) = tree.get_node_mut(right_toc_scroll) {
                            let cur_max: Length = sn.style_ref().get_layout().get_max_height();
                            let needs_max_update: bool = match cur_max {
                                Length::Px(px) => (px - avail_h).abs() > 1.0,
                                _ => true,
                            };
                            if needs_max_update {
                                sn.get_mut_style()
                                    .get_mut_layout()
                                    .set_max_height(Length::Px(avail_h));
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(right_toc_scroll, dirty_l | DIRTY_PAINT);
                            }
                        }
                        if let Some(wide_rect) = tree.node_screen_bounds(wide_row_node) {
                            let toc_h: f32 = tree
                                .get_node(right_toc_host)
                                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                                .unwrap_or(0.0)
                                .min(avail_h);
                            let pin_screen_y: f32 = scroll_rect.get_y() + 16.0;
                            let max_sticky: f32 = (wide_rect.get_height() - toc_h).max(0.0);
                            let sticky_y: f32 =
                                (pin_screen_y - wide_rect.get_y()).clamp(0.0, max_sticky);
                            if let Some(n) = tree.get_node_mut(right_toc_host) {
                                let cur_ty: f32 =
                                    n.style_ref().get_paint().get_transform().get_translate_y();
                                if (cur_ty - sticky_y).abs() > 0.25 {
                                    n.get_mut_style().get_mut_paint().set_transform(
                                        Transform2D::new(0.0, sticky_y, 1.0, 1.0, 0.0),
                                    );
                                    tree.mark_dirty(right_toc_host, DIRTY_PAINT);
                                }
                            }
                        }
                    }
                    if next_slug.is_none() {
                        next_slug = compute_active_toc_slug_for_scroll(
                            tree,
                            body_node,
                            scroll_id,
                            &toc_items_owned,
                        );
                    }
                    let target_slug: String = next_slug
                        .clone()
                        .unwrap_or_else(|| toc_slug_sig.get_untracked());
                    if is_wide
                        && !target_slug.is_empty()
                        && let Ok(map) = row_nodes_for_spy.try_borrow()
                        && let Some(&toc_row_id) = map.get(&target_slug)
                    {
                        let _: bool =
                            scroll_node_into_scroll_view(tree, right_toc_scroll, toc_row_id, 20.0);
                    }
                },
                (),
            );
            if consumed_anchor {
                let _: bool = pending_anchor_sig.set_if_changed(None);
            }
            if let Some(slug) = next_slug {
                let _: bool = toc_slug_sig.set_if_changed(slug);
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
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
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
                            inlines: parse_markdown_inlines(text)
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
pub fn mount_doc_page(page: &DocPage, tokens: ThemeTokens) -> NodeId {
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
    let meta_node: NodeId = meta_bar.mount();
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
    let body_node: NodeId = if !page.get_markdown_body().trim().is_empty() {
        EuvMarkdown::new(page.get_markdown_body().clone(), tokens)
            .style(style! {
                text_select: TextSelectMode::SelectAndCopy
            })
            .asset_base("./")
            .mount()
    } else {
        mount_fallback_doc_blocks(page, "./", tokens)
    };
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_MD
            }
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

/// Registers every page in `state.site` lazily onto `state.router` with `PageRetention::Freeze`.
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared reactive viewer state.
fn ensure_docs_routes_registered(state: &DocsViewerState) {
    if state.get_router_ready().replace(true) {
        return;
    }
    let mut router: EuvRouter = state.get_router().clone();
    for page in state.get_site().get_pages().iter() {
        let route_pattern: String = page.get_route().clone();
        let route_path: String = route_pattern.clone();
        let route_title: String = page.get_title().clone();
        let st: DocsViewerState = state.clone();
        router = router.route_with_retention(
            &route_pattern,
            &route_title,
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let tok: ThemeTokens = untracked(|| st.get_theme().get_tokens().get());
                match st.get_site().find_by_route(&route_path) {
                    Some(p) => mount_doc_page_with_context(p, &st, tok),
                    None => view! {
                        EuvEmpty {
                            title: EMPTY_PAGE_TITLE.to_string()
                            description: EMPTY_PAGE_MSG.to_string()
                            tokens: tok
                        }
                    },
                }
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
    vp: Size,
    safe: SafeAreaInsets,
    desired_w: f32,
    desired_h: f32,
) -> (f32, f32, f32, f32) {
    let vp_w: f32 = vp.get_width().max(320.0);
    let vp_h: f32 = vp.get_height().max(320.0);
    let margin: f32 = DOCS_DROPDOWN_EDGE_MARGIN;
    let safe_l: f32 = safe.get_left().max(0.0);
    let safe_r: f32 = safe.get_right().max(0.0);
    let safe_t: f32 = safe.get_top().max(0.0);
    let safe_b: f32 = safe.get_bottom().max(0.0);
    let max_avail_w: f32 = (vp_w - safe_l - safe_r - margin * 2.0).max(152.0);
    let menu_w: f32 = desired_w.min(max_avail_w);
    let anchor_opt: Option<Rect> = scene.with_read(
        |tree: &SceneTree| {
            for &tid in triggers.iter() {
                if tree.is_node_visible(tid)
                    && let Some(r) = tree.node_screen_bounds(tid)
                    && r.get_width() > 4.0
                    && r.get_height() > 4.0
                {
                    return Some(r);
                }
            }
            None
        },
        None,
    );
    let (raw_left, raw_top): (f32, f32) = match anchor_opt {
        Some(r) => (
            r.get_x() + r.get_width() - menu_w,
            r.get_y() + r.get_height() + 6.0,
        ),
        None => (
            vp_w - safe_r - menu_w - margin,
            SHELL_DESKTOP_HEADER_HEIGHT + safe_t + 6.0,
        ),
    };
    let min_left: f32 = safe_l + margin;
    let max_left: f32 = (vp_w - safe_r - menu_w - margin).max(min_left);
    let left: f32 = raw_left.clamp(min_left, max_left);
    let min_top: f32 = safe_t + margin;
    let top_clamped: f32 = raw_top.max(min_top);
    let avail_below: f32 = (vp_h - safe_b - top_clamped - margin).max(120.0);
    let max_h: f32 = desired_h.min(avail_below).max(120.0);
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
/// - `Signal<String>` - Active canonical route signal.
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
    active_route: Signal<String>,
    row_registry: &Rc<RefCell<HashMap<String, NodeId>>>,
    tokens: ThemeTokens,
) -> NodeId {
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
        let tok: ThemeTokens = use_live_tokens(tokens);
        let lp: ThemePalette = tok.get_palette();
        let lg: ThemeGeometry = tok.get_geometry();
        let cur: String = active_route.get();
        let is_active: bool = route_for_style.as_deref() == Some(cur.as_str());
        let is_hov: bool = hovered_sig.get();
        let bg: Color = if is_active {
            lp.surface(SurfaceRole::Primary).get_bg()
        } else if is_hov {
            lp.surface(SurfaceRole::Accent).get_bg()
        } else {
            COLOR_TRANSPARENT
        };
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .min_height(Length::Px(32.0))
            .align(AlignItems::Center)
            .gap(SPACE_XS)
            .padding(Edges::symmetric(5.0, SPACE_SM))
            .background(bg)
            .radius(lg.get_radius_sm())
            .overflow(Overflow::Hidden)
            .cursor(CursorIcon::Pointer)
    };
    let route_for_txt: Option<String> = direct_route.clone();
    let txt_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        let cur: String = active_route.get();
        let is_active: bool = route_for_txt.as_deref() == Some(cur.as_str());
        let is_hov: bool = hovered_sig.get();
        let fg: Color = if is_active {
            lp.surface(SurfaceRole::Primary).get_fg()
        } else if is_hov {
            lp.surface(SurfaceRole::Accent).get_fg()
        } else if is_dir {
            lp.get_foreground()
        } else {
            lp.get_muted_foreground()
        };
        Style::default()
            .flex_grow(1.0)
            .flex_shrink(1.0)
            .min_width(Length::Px(0.0))
            .font_size(if is_dir && depth == 0 { 13.0 } else { 12.5 })
            .font_weight(if is_active {
                FontWeight::Medium
            } else {
                FontWeight::Normal
            })
            .color(fg)
            .overflow(Overflow::Hidden)
            .text_overflow(TextOverflow::Ellipsis)
    };
    let route_for_click: Option<String> = direct_route.clone();
    let first_for_click: Option<String> = first_child;
    let on_row_click = move |_: &UiEvent| {
        if !is_dir {
            if let Some(target) = route_for_click.as_ref() {
                let _: bool = active_route.set_if_changed(target.clone());
            }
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
            }
            return;
        }
        if !has_own_content {
            if has_children {
                let _: bool = expanded_sig.set_if_changed(true);
            }
            if let Some(target) = first_for_click.as_ref() {
                let _: bool = active_route.set_if_changed(target.clone());
            }
            return;
        }
        if has_children {
            let cur_route: String = active_route.get_untracked();
            let already_active: bool = route_for_click.as_deref() == Some(cur_route.as_str());
            if already_active && collapsible {
                let _: bool = expanded_sig.update(|v: &mut bool| *v = !*v);
            } else {
                let _: bool = expanded_sig.set_if_changed(true);
            }
        }
        if let Some(target) = route_for_click.as_ref() {
            let _: bool = active_route.set_if_changed(target.clone());
        }
    };
    let on_chev_click = move |_: &UiEvent| {
        if collapsible {
            let _: bool = expanded_sig.update(|v: &mut bool| *v = !*v);
        }
    };
    let on_row_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_row_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
    };
    let route_for_chev: Option<String> = direct_route;
    let paint_chev = move |bounds: Rect, dl: &mut DisplayList| {
        let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
        let cur: String = active_route.get_untracked();
        let is_active: bool = route_for_chev.as_deref() == Some(cur.as_str());
        let col: Color = if is_active {
            lp.surface(SurfaceRole::Primary).get_fg()
        } else {
            lp.get_muted_foreground()
        };
        draw_docs_tree_chevron(bounds, dl, col, expanded_sig.get_untracked());
    };
    let lock_dot_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .width(Length::Px(6.0))
            .height(Length::Px(6.0))
            .flex_shrink(0.0)
            .radius(RADIUS_PILL)
            .background(lp.get_warning())
    };
    let children_data: Vec<DocCatalogNode> = node.get_children().clone();
    let reg_for_children: Rc<RefCell<HashMap<String, NodeId>>> = Rc::clone(row_registry);
    let build_children_lazy = move || -> Vec<NodeId> {
        if !expanded_sig.get() {
            return Vec::new();
        }
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        children_data
            .iter()
            .map(|child: &DocCatalogNode| {
                mount_docs_catalog_branch(
                    child,
                    depth + 1,
                    expand_top_default,
                    active_route,
                    &reg_for_children,
                    live_tok,
                )
            })
            .collect()
    };
    let child_row_style = move || -> Style {
        let is_open: bool = expanded_sig.get();
        Style::default()
            .row()
            .display(if is_open {
                Display::Flex
            } else {
                Display::None
            })
            .width(Length::Percent(100.0))
            .padding(Edges::new(2.0, 0.0, 2.0, 10.0))
            .gap(SPACE_SM)
            .align(AlignItems::Stretch)
    };
    let tree_guide_style = move || -> Style {
        let lp: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .width(Length::Px(1.0))
            .flex_shrink(0.0)
            .background(lp.get_border())
    };
    let mut row_node: NodeId = NodeId::default();
    let mut chev_canvas: NodeId = NodeId::default();
    let branch_node: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: 2.0
            }
            row {
                node_ref: row_node
                bind_style: row_style
                role: if is_dir { A11yRole::Button } else { A11yRole::Link }
                a11y_label: title_owned.clone()
                on_click: on_row_click
                on_pointer_enter: on_row_enter
                on_pointer_leave: on_row_leave
                if is_dir && has_children {
                    row {
                        style: {
                            width: Length::Px(16.0)
                            height: Length::Px(16.0)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            cursor: CursorIcon::Pointer
                            stop_event_propagation: true
                        }
                        on_click: on_chev_click
                        canvas {
                            node_ref: chev_canvas
                            style: {
                                width: Length::Px(10.0)
                                height: Length::Px(10.0)
                            }
                            painter: paint_chev
                        }
                    }
                }
                text {
                    bind_style: txt_style
                    { title_owned }
                }
                if locked {
                    view {
                        bind_style: lock_dot_style
                    }
                }
            }
            if is_dir && has_children {
                row {
                    bind_style: child_row_style
                    view {
                        bind_style: tree_guide_style
                    }
                    column {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            gap: 2.0
                        }
                        bind_children: build_children_lazy
                    }
                }
            }
        }
    };
    if let Some(route_key) = node.try_get_route().as_deref()
        && let Ok(mut map) = row_registry.try_borrow_mut()
    {
        let _: Option<NodeId> = map.insert(route_key.to_string(), row_node);
    }
    if is_dir && has_children {
        let ctx: Context = current_context();
        let sc: SceneHandle = ctx.get_scene().clone();
        let (branch_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let cur: String = active_route.get();
                if node_for_ancestor.contains_route(&cur) {
                    let _: bool = expanded_sig.set_if_changed(true);
                }
            });
            Effect::new(move || {
                let _: bool = expanded_sig.get();
                let _: String = active_route.get();
                let _: ThemeTokens = use_live_tokens(tokens);
                sc.with_write(
                    |tree: &mut SceneTree| {
                        tree.mark_dirty(chev_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(branch_node, branch_scope);
            },
            (),
        );
    }
    branch_node
}

/// Mounts the pure filesystem-mirrored documentation left sidebar tree (without any sidebar search input).
///
/// # Arguments
///
/// - `&DocsViewerState` - Shared documentation viewer state.
/// - `ThemeTokens` - Base design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted recursive directory catalog tree container.
fn mount_docs_catalog_tree(state: &DocsViewerState, tokens: ThemeTokens) -> NodeId {
    let active_route: Signal<String> = state.get_active_route();
    let row_registry: &Rc<RefCell<HashMap<String, NodeId>>> = state.get_catalog_row_nodes();
    if let Ok(mut map) = row_registry.try_borrow_mut() {
        map.clear();
    }
    let total_pages: usize = state.get_site().get_pages().len();
    let expand_top_default: bool = total_pages <= 24;
    let nodes: Vec<NodeId> = state
        .get_catalog_tree()
        .iter()
        .map(|entry: &DocCatalogNode| {
            mount_docs_catalog_branch(
                entry,
                0,
                expand_top_default,
                active_route,
                row_registry,
                tokens,
            )
        })
        .collect();
    let root: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                padding: Edges::new(0.0, 0.0, SPACE_LG, 0.0)
                gap: 2.0
            }
            role: A11yRole::Navigation
            ..nodes
        }
    };
    state.get_sidebar_root().set(root);
    root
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
    let mut ctx: Context = current_context();
    let open_sig: Signal<bool> = state.get_locale_menu_open();
    let last_href_sig: Signal<String> = state.get_last_locale_href();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let p: ThemePalette = init_tok.get_palette();
    let g: ThemeGeometry = init_tok.get_geometry();
    let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
    let menu_r: f32 = g.get_radius_lg();
    let item_r: f32 = concentric_radius(menu_r, CONTROL_INSET);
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
        let target_href: String =
            resolve_locale_switch_href(active_prefix.as_str(), loc.get_prefix().as_str());
        let (init_bg, init_fg): (Color, Color) = if is_cur {
            let s: SurfaceColors = p.surface(SurfaceRole::Primary);
            (s.get_bg(), s.get_fg())
        } else {
            (COLOR_TRANSPARENT, card_s.get_fg())
        };
        let on_pick_locale = move |_: &UiEvent| {
            let _: bool = last_href_sig.set_if_changed(target_href.clone());
            let _: bool = open_sig.set_if_changed(false);
            #[cfg(target_arch = "wasm32")]
            open_browser_url(&target_href, false);
        };
        let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
            if is_cur {
                let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
                let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                draw_euv_icon(EuvIconName::Check, bounds, dl, fg);
            }
        };
        let mut txt_id: NodeId = NodeId::default();
        let mut chk_id: NodeId = NodeId::default();
        let row_id: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(DOCS_DROPDOWN_ITEM_HEIGHT)
                    padding: Edges::symmetric(0.0, SPACE_SM)
                    align: AlignItems::Center
                    gap: SPACE_SM
                    background: init_bg
                    radius: item_r
                    overflow: Overflow::Hidden
                    cursor: CursorIcon::Pointer
                    stop_event_propagation: true
                }
                role: A11yRole::MenuItem
                a11y_label: display_lbl.clone()
                on_click: on_pick_locale
                text {
                    node_ref: txt_id
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        font_size: 13.0
                        font_weight: if is_cur { FontWeight::SemiBold } else { FontWeight::Normal }
                        color: init_fg
                        overflow: Overflow::Hidden
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { display_lbl }
                }
                canvas {
                    node_ref: chk_id
                    style: {
                        width: Length::Px(13.0)
                        height: Length::Px(13.0)
                        flex_shrink: 0.0
                    }
                    painter: paint_check
                }
            }
        };
        ctx.on_pointer_enter(row_id, move |_: &UiEvent| {
            let _: bool = hovered_idx.set_if_changed(Some(idx));
        });
        ctx.on_pointer_leave(row_id, move |_: &UiEvent| {
            if hovered_idx.get_untracked() == Some(idx) {
                let _: bool = hovered_idx.set_if_changed(None);
            }
        });
        item_rows.push((row_id, txt_id, chk_id, is_cur));
        item_nodes.push(row_id);
    }
    let est_h: f32 =
        (locales.len() as f32) * (DOCS_DROPDOWN_ITEM_HEIGHT + CONTROL_INSET) + CONTROL_INSET * 2.0;
    let mut card: NodeId = NodeId::default();
    let portal: NodeId = view! {
        portal {
            style: {
                display: Display::None
                position: Position::Fixed
                inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
                background: COLOR_TRANSPARENT
                pointer_events: PointerEvents::None
                stop_scroll_propagation: true
                z_index: DOCS_DROPDOWN_Z_INDEX
            }
            column {
                node_ref: card
                style: {
                    position: Position::Absolute
                    inset: (Some(SHELL_DESKTOP_HEADER_HEIGHT + 6.0), None, None, Some(8.0))
                    width: Length::Px(DOCS_LOCALE_MENU_WIDTH)
                    padding: Edges::all(CONTROL_INSET)
                    gap: CONTROL_INSET
                    background: card_s.get_bg()
                    border: (g.get_border_width(), card_s.get_border())
                    radius: menu_r
                    shadow: g.get_shadow_lg()
                    overflow: Overflow::Hidden
                    stop_event_propagation: true
                }
                role: A11yRole::Menu
                a11y_label: BTN_LOCALE_A11Y.to_string()
                ..item_nodes
            }
        }
    };
    ctx.on_click(portal, move |ev: &UiEvent| {
        if ev.get_target() == portal {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    for key_target in [portal, card].into_iter() {
        ctx.on_key(key_target, move |ev: &UiEvent| {
            let is_esc: bool = matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Escape, _))
                || matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Back, _));
            if is_esc && open_sig.get_untracked() {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
    }
    let sc_pos: SceneHandle = ctx.get_scene().clone();
    let sc_paint: SceneHandle = sc_pos.clone();
    let owned_nodes: Vec<NodeId> = {
        let mut v: Vec<NodeId> = Vec::with_capacity(item_rows.len() * 3 + 2);
        v.push(portal);
        v.push(card);
        for &(rid, tid, cid, _) in item_rows.iter() {
            v.push(rid);
            v.push(tid);
            v.push(cid);
        }
        v
    };
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open_sig, DOCS_LOCALE_OVERLAY_NAME, DOCS_DROPDOWN_Z_INDEX);
        let _: Effect = Effect::new(move || {
            let is_open: bool = open_sig.get();
            let vp: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let (left, top, width, _): (f32, f32, f32, f32) = docs_dropdown_anchor_rect(
                &sc_pos,
                &triggers,
                vp,
                safe,
                DOCS_LOCALE_MENU_WIDTH,
                est_h.min(DOCS_DROPDOWN_MAX_HEIGHT),
            );
            if !is_open {
                let _: bool = hovered_idx.set_if_changed(None);
            }
            sc_pos.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(n) = tree.get_node_mut(card) {
                        let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                        lay.set_left(Some(left))
                            .set_top(Some(top))
                            .set_width(Length::Px(width));
                        tree.mark_dirty(card, dirty_all);
                    }
                    if let Some(n) = tree.get_node_mut(portal) {
                        let st: &mut Style = n.get_mut_style();
                        st.get_mut_layout().set_display(if is_open {
                            Display::Flex
                        } else {
                            Display::None
                        });
                        st.get_mut_paint().set_pointer_events(if is_open {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        });
                        tree.mark_dirty(portal, dirty_all);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let hov: Option<usize> = hovered_idx.get();
            let tok: ThemeTokens = use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let cs: SurfaceColors = lp.surface(SurfaceRole::Card);
            let ps: SurfaceColors = lp.surface(SurfaceRole::Primary);
            let ac: SurfaceColors = lp.surface(SurfaceRole::Accent);
            sc_paint.with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(card) {
                        n.get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(cs.get_bg()))
                            .set_border(Border::new(lg.get_border_width(), cs.get_border()))
                            .set_shadow(Some(lg.get_shadow_lg()));
                        tree.mark_dirty(card, DIRTY_PAINT);
                    }
                    for (idx, &(rid, tid, cid, is_cur)) in item_rows.iter().enumerate() {
                        let is_hov: bool = hov == Some(idx);
                        let (bg, fg): (Color, Color) = if is_cur {
                            (ps.get_bg(), ps.get_fg())
                        } else if is_hov {
                            (ac.get_bg(), ac.get_fg())
                        } else {
                            (COLOR_TRANSPARENT, cs.get_fg())
                        };
                        if let Some(n) = tree.get_node_mut(rid) {
                            n.get_mut_style().get_mut_paint().set_background(Some(bg));
                            tree.mark_dirty(rid, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(tid) {
                            n.get_mut_style().get_mut_text().set_color(fg);
                            tree.mark_dirty(tid, DIRTY_PAINT);
                        }
                        tree.mark_dirty(cid, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(portal, scope);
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
    let mut ctx: Context = current_context();
    let open_sig: Signal<bool> = state.get_scheme_menu_open();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let p: ThemePalette = init_tok.get_palette();
    let g: ThemeGeometry = init_tok.get_geometry();
    let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
    let menu_r: f32 = g.get_radius_lg();
    let item_r: f32 = concentric_radius(menu_r, CONTROL_INSET);
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    let init_scheme: DesignScheme = scheme_sig.get_untracked();
    let init_mode: ThemeMode = mode_sig.get_untracked();
    let hovered_idx: Signal<Option<usize>> = Signal::new(None);
    let mut item_handles: Vec<(DesignScheme, NodeId, NodeId, NodeId, NodeId)> =
        Vec::with_capacity(all_schemes.len());
    let mut item_nodes: Vec<NodeId> = Vec::with_capacity(all_schemes.len());
    for (idx, scheme) in all_schemes.into_iter().enumerate() {
        let is_sel: bool = scheme == init_scheme;
        let (init_bg, init_fg): (Color, Color) = if is_sel {
            let ps: SurfaceColors = p.surface(SurfaceRole::Primary);
            (ps.get_bg(), ps.get_fg())
        } else {
            (COLOR_TRANSPARENT, card_s.get_fg())
        };
        let init_swatch: Color = ThemeTokens::resolve(scheme, init_mode)
            .get_palette()
            .get_primary();
        let lbl_str: &'static str = docs_scheme_display_label(scheme);
        let on_pick_scheme = move |_: &UiEvent| {
            let _: bool = scheme_sig.set_if_changed(scheme);
            let _: bool = open_sig.set_if_changed(false);
        };
        let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
            if scheme_sig.get_untracked() == scheme {
                let lp: ThemePalette = live_tokens_untracked(tokens).get_palette();
                let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                draw_euv_icon(EuvIconName::Check, bounds, dl, fg);
            }
        };
        let mut dot_id: NodeId = NodeId::default();
        let mut txt_id: NodeId = NodeId::default();
        let mut chk_id: NodeId = NodeId::default();
        let row_id: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(DOCS_DROPDOWN_ITEM_HEIGHT)
                    padding: Edges::symmetric(0.0, SPACE_SM)
                    align: AlignItems::Center
                    gap: SPACE_SM
                    background: init_bg
                    radius: item_r
                    overflow: Overflow::Hidden
                    cursor: CursorIcon::Pointer
                    stop_event_propagation: true
                }
                role: A11yRole::MenuItem
                a11y_label: lbl_str.to_string()
                on_click: on_pick_scheme
                view {
                    node_ref: dot_id
                    style: {
                        width: Length::Px(12.0)
                        height: Length::Px(12.0)
                        flex_shrink: 0.0
                        background: init_swatch
                        border: (1.0, p.get_border())
                        radius: RADIUS_PILL
                    }
                }
                text {
                    node_ref: txt_id
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        font_size: 13.0
                        font_weight: if is_sel { FontWeight::SemiBold } else { FontWeight::Normal }
                        color: init_fg
                        overflow: Overflow::Hidden
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { lbl_str }
                }
                canvas {
                    node_ref: chk_id
                    style: {
                        width: Length::Px(13.0)
                        height: Length::Px(13.0)
                        flex_shrink: 0.0
                    }
                    painter: paint_check
                }
            }
        };
        ctx.on_pointer_enter(row_id, move |_: &UiEvent| {
            let _: bool = hovered_idx.set_if_changed(Some(idx));
        });
        ctx.on_pointer_leave(row_id, move |_: &UiEvent| {
            if hovered_idx.get_untracked() == Some(idx) {
                let _: bool = hovered_idx.set_if_changed(None);
            }
        });
        item_handles.push((scheme, row_id, dot_id, txt_id, chk_id));
        item_nodes.push(row_id);
    }
    let mut card: NodeId = NodeId::default();
    let mut scroll_list: NodeId = NodeId::default();
    let portal: NodeId = view! {
        portal {
            style: {
                display: Display::None
                position: Position::Fixed
                inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
                background: COLOR_TRANSPARENT
                pointer_events: PointerEvents::None
                stop_scroll_propagation: true
                z_index: DOCS_DROPDOWN_Z_INDEX
            }
            column {
                node_ref: card
                style: {
                    position: Position::Absolute
                    inset: (Some(SHELL_DESKTOP_HEADER_HEIGHT + 6.0), None, None, Some(8.0))
                    width: Length::Px(DOCS_SCHEME_MENU_WIDTH)
                    padding: Edges::all(CONTROL_INSET)
                    background: card_s.get_bg()
                    border: (g.get_border_width(), card_s.get_border())
                    radius: menu_r
                    shadow: g.get_shadow_lg()
                    overflow: Overflow::Hidden
                    stop_event_propagation: true
                }
                role: A11yRole::Menu
                a11y_label: BTN_SCHEME_A11Y.to_string()
                scroll {
                    node_ref: scroll_list
                    style: {
                        Style::default().column()
                        width: Length::Percent(100.0)
                        max_height: Length::Px(DOCS_DROPDOWN_MAX_HEIGHT)
                        gap: CONTROL_INSET
                    }
                    ..item_nodes
                }
            }
        }
    };
    ctx.on_click(portal, move |ev: &UiEvent| {
        if ev.get_target() == portal {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    for key_target in [portal, card].into_iter() {
        ctx.on_key(key_target, move |ev: &UiEvent| {
            let is_esc: bool = matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Escape, _))
                || matches!(ev.get_kind(), UiEventKind::KeyDown(KeyCode::Back, _));
            if is_esc && open_sig.get_untracked() {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
    }
    let sc_pos: SceneHandle = ctx.get_scene().clone();
    let sc_paint: SceneHandle = sc_pos.clone();
    let owned_nodes: Vec<NodeId> = {
        let mut v: Vec<NodeId> = Vec::with_capacity(item_handles.len() * 4 + 3);
        v.push(portal);
        v.push(card);
        v.push(scroll_list);
        for &(_, rid, did, tid, cid) in item_handles.iter() {
            v.push(rid);
            v.push(did);
            v.push(tid);
            v.push(cid);
        }
        v
    };
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect =
            EuvOverlayStack::bind_signal(open_sig, DOCS_SCHEME_OVERLAY_NAME, DOCS_DROPDOWN_Z_INDEX);
        let _: Effect = Effect::new(move || {
            let is_open: bool = open_sig.get();
            let vp: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let (left, top, width, max_h): (f32, f32, f32, f32) = docs_dropdown_anchor_rect(
                &sc_pos,
                &triggers,
                vp,
                safe,
                DOCS_SCHEME_MENU_WIDTH,
                DOCS_DROPDOWN_MAX_HEIGHT,
            );
            if !is_open {
                let _: bool = hovered_idx.set_if_changed(None);
            }
            let inner_max_h: f32 = (max_h - CONTROL_INSET * 2.0).max(96.0);
            sc_pos.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(n) = tree.get_node_mut(scroll_list) {
                        n.get_mut_style()
                            .get_mut_layout()
                            .set_max_height(Length::Px(inner_max_h));
                        tree.mark_dirty(scroll_list, dirty_all);
                    }
                    if let Some(n) = tree.get_node_mut(card) {
                        let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                        lay.set_left(Some(left))
                            .set_top(Some(top))
                            .set_width(Length::Px(width));
                        tree.mark_dirty(card, dirty_all);
                    }
                    if let Some(n) = tree.get_node_mut(portal) {
                        let st: &mut Style = n.get_mut_style();
                        st.get_mut_layout().set_display(if is_open {
                            Display::Flex
                        } else {
                            Display::None
                        });
                        st.get_mut_paint().set_pointer_events(if is_open {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        });
                        tree.mark_dirty(portal, dirty_all);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let cur_scheme: DesignScheme = scheme_sig.get();
            let cur_mode: ThemeMode = mode_sig.get();
            let hov: Option<usize> = hovered_idx.get();
            let tok: ThemeTokens = use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let cs: SurfaceColors = lp.surface(SurfaceRole::Card);
            let ps: SurfaceColors = lp.surface(SurfaceRole::Primary);
            let ac: SurfaceColors = lp.surface(SurfaceRole::Accent);
            sc_paint.with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(card) {
                        n.get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(cs.get_bg()))
                            .set_border(Border::new(lg.get_border_width(), cs.get_border()))
                            .set_shadow(Some(lg.get_shadow_lg()));
                        tree.mark_dirty(card, DIRTY_PAINT);
                    }
                    for (idx, &(sc_item, rid, did, tid, cid)) in item_handles.iter().enumerate() {
                        let is_sel: bool = sc_item == cur_scheme;
                        let is_hov: bool = hov == Some(idx);
                        let (bg, fg): (Color, Color) = if is_sel {
                            (ps.get_bg(), ps.get_fg())
                        } else if is_hov {
                            (ac.get_bg(), ac.get_fg())
                        } else {
                            (COLOR_TRANSPARENT, cs.get_fg())
                        };
                        let sw_col: Color = ThemeTokens::resolve(sc_item, cur_mode)
                            .get_palette()
                            .get_primary();
                        let sw_border: Color = if is_sel {
                            ps.get_fg().with_alpha(160)
                        } else {
                            lp.get_border()
                        };
                        if let Some(n) = tree.get_node_mut(rid) {
                            n.get_mut_style().get_mut_paint().set_background(Some(bg));
                            tree.mark_dirty(rid, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(did) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(sw_col))
                                .set_border(Border::new(1.0, sw_border));
                            tree.mark_dirty(did, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(tid) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(fg)
                                .set_weight(if is_sel {
                                    FontWeight::SemiBold
                                } else {
                                    FontWeight::Normal
                                });
                            tree.mark_dirty(tid, DIRTY_PAINT);
                        }
                        tree.mark_dirty(cid, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(portal, scope);
        },
        (),
    );
    portal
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
pub fn mount_docs_viewer_with_state(state: &DocsViewerState) -> NodeId {
    provide_theme(state.get_theme().clone());
    ensure_docs_routes_registered(state);
    let tokens: ThemeTokens = untracked(|| state.get_theme().get_tokens().get());
    let active_route: Signal<String> = state.get_active_route();
    let cmd_open: Signal<bool> = state.get_cmd_open();
    let cmd_query: Signal<String> = state.get_cmd_query();
    let locale_open: Signal<bool> = state.get_locale_menu_open();
    let scheme_open: Signal<bool> = state.get_scheme_menu_open();
    let all_pages: &[DocPage] = state.get_site().get_pages().as_slice();
    let mut cmd_routes: Vec<String> = Vec::with_capacity(all_pages.len());
    let mut cmd_items: Vec<String> = Vec::with_capacity(all_pages.len() + 2);
    for page in all_pages.iter() {
        if !page.has_readable_content() {
            continue;
        }
        cmd_routes.push(page.get_route().clone());
        cmd_items.push(format!("{} — {}", page.get_title(), page.get_section()));
    }
    let toggle_idx: usize = cmd_items.len();
    cmd_items.push(CMD_ACTION_TOGGLE_MODE.to_string());
    let scheme_idx: usize = cmd_items.len();
    cmd_items.push(CMD_ACTION_NEXT_SCHEME.to_string());
    let cmd_sel: Signal<Option<usize>> = Signal::new(None);
    let cmd_list: NodeId = view! {
        EuvCommand {
            items: cmd_items
            selected: cmd_sel
            tokens: tokens
            query: cmd_query
            placeholder: CMD_PLACEHOLDER
        }
    };
    let cmd_state: DocsViewerState = state.clone();
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(idx) = cmd_sel.get() {
                if let Some(target) = cmd_routes.get(idx) {
                    let _: bool = active_route.set_if_changed(target.clone());
                } else if idx == toggle_idx {
                    cmd_state.toggle_theme_mode();
                } else if idx == scheme_idx {
                    cmd_state.next_scheme();
                }
                let _: bool = cmd_sel.set_if_changed(None);
                let _: bool = cmd_open.set_if_changed(false);
            }
        })
    });
    let cmd_modal: NodeId = view! {
        EuvModal {
            open: cmd_open
            title: CMD_MODAL_TITLE.to_string()
            body: cmd_list
            tokens: tokens
        }
    };
    let mut rctx: Context = current_context();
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
                    remap_subtree_theme_in_place(tree, cmd_modal, old_tok, next_tok);
                },
                (),
            );
        })
    });
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(cmd_modal, cmd_scope);
            tree.attach_scope(cmd_modal, modal_theme_scope);
        },
        (),
    );
    let router: EuvRouter = state.get_router().clone();
    let cur_route: String = active_route.get_untracked();
    if router.get_current_path().get_untracked() != cur_route {
        router.replace(&cur_route);
    }
    let breadcrumb_sig: Signal<String> = Signal::new(state.breadcrumb_for_route(&cur_route));
    let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_LG));
    let swipe_routes: Vec<String> = state.ordered_routes();
    let state_sync: DocsViewerState = state.clone();
    let router_sync_in: EuvRouter = router.clone();
    let router_path_sig: Signal<String> = router.get_current_path();
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let target: String = active_route.get();
            let _: bool = breadcrumb_sig.set_if_changed(state_sync.breadcrumb_for_route(&target));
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
    let outlet_node: NodeId = router
        .outlet(move |matched: &EuvRouteMatch| {
            let tok: ThemeTokens = untracked(|| state_fallback.get_theme().get_tokens().get());
            match state_fallback
                .get_site()
                .find_by_route(matched.get_path())
                .or_else(|| state_fallback.get_site().get_pages().first())
            {
                Some(p) => mount_doc_page_with_context(p, &state_fallback, tok),
                None => view! {
                    EuvEmpty {
                        title: EMPTY_PAGE_TITLE.to_string()
                        description: EMPTY_PAGE_MSG.to_string()
                        tokens: tok
                    }
                },
            }
        })
        .with_theme(state.get_theme().clone())
        .with_page_padding(page_pad_sig)
        .with_route_order(swipe_routes.clone())
        .mount();
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(outlet_node, sync_scope);
        },
        (),
    );
    let sidebar_node: NodeId = mount_docs_catalog_tree(state, tokens);
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let has_multi_locales: bool = state.get_site().get_locales().len() > 1;
    let search_pill_lbl: &'static str = state.search_button_label();
    let icon_btn_style_desk = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        Style::default()
            .row()
            .width(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .height(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .flex_shrink(0.0)
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_md())
            .cursor(CursorIcon::Pointer)
    };
    let icon_btn_style_mob = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        Style::default()
            .row()
            .width(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .height(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .flex_shrink(0.0)
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_md())
            .cursor(CursorIcon::Pointer)
    };
    let search_pill_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        Style::default()
            .row()
            .min_width(Length::Px(136.0))
            .height(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .flex_shrink(0.0)
            .padding(Edges::symmetric(0.0, 10.0))
            .justify(JustifyContent::SpaceBetween)
            .align(AlignItems::Center)
            .gap(SPACE_SM)
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_md())
            .cursor(CursorIcon::Pointer)
    };
    let search_lbl_style = move || -> Style {
        let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
        Style::default()
            .font_size(12.5)
            .color(live_p.get_muted_foreground())
    };
    let kbd_badge_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        Style::default()
            .padding(Edges::symmetric(1.0, 5.0))
            .background(live_p.get_muted())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_sm())
            .font_size(11.0)
            .color(live_p.get_muted_foreground())
    };
    let paint_search_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_search_icon(bounds, dl, live_p.get_muted_foreground());
    };
    let paint_search_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_search_icon(bounds, dl, live_p.get_foreground());
    };
    let paint_globe_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_globe_icon(bounds, dl, live_p.get_foreground());
    };
    let paint_globe_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_globe_icon(bounds, dl, live_p.get_foreground());
    };
    let paint_scheme_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_palette_icon(bounds, dl, live_p.get_foreground(), live_p.get_primary());
    };
    let paint_scheme_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_palette_icon(bounds, dl, live_p.get_foreground(), live_p.get_primary());
    };
    let paint_mode_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        match theme_mode_sig.get_untracked() {
            ThemeMode::Dark => draw_docs_sun_icon(bounds, dl, live_p.get_foreground()),
            ThemeMode::Light => draw_docs_moon_star_icon(bounds, dl, live_p.get_foreground()),
        }
    };
    let paint_mode_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        match theme_mode_sig.get_untracked() {
            ThemeMode::Dark => draw_docs_sun_icon(bounds, dl, live_p.get_foreground()),
            ThemeMode::Light => draw_docs_moon_star_icon(bounds, dl, live_p.get_foreground()),
        }
    };
    let st_mode_desk: DocsViewerState = state.clone();
    let st_mode_mob: DocsViewerState = state.clone();
    let on_open_cmd_desk = move |_: &UiEvent| {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_open_cmd_mob = move |_: &UiEvent| {
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_toggle_locale_desk = move |_: &UiEvent| {
        let next: bool = !locale_open.get_untracked();
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(next);
    };
    let on_toggle_locale_mob = move |_: &UiEvent| {
        let next: bool = !locale_open.get_untracked();
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(next);
    };
    let on_toggle_scheme_desk = move |_: &UiEvent| {
        let next: bool = !scheme_open.get_untracked();
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(next);
    };
    let on_toggle_scheme_mob = move |_: &UiEvent| {
        let next: bool = !scheme_open.get_untracked();
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(next);
    };
    let on_toggle_mode_desk = move |_: &UiEvent| {
        st_mode_desk.toggle_theme_mode();
    };
    let on_toggle_mode_mob = move |_: &UiEvent| {
        st_mode_mob.toggle_theme_mode();
    };
    let mut locale_btn_desk: NodeId = NodeId::default();
    let mut locale_btn_mob: NodeId = NodeId::default();
    let mut scheme_btn_desk: NodeId = NodeId::default();
    let mut scheme_btn_mob: NodeId = NodeId::default();
    let top_actions: NodeId = view! {
        row {
            style: {
                gap: SPACE_XS
                align: AlignItems::Center
            }
            row {
                bind_style: search_pill_style
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_click: on_open_cmd_desk
                row {
                    style: {
                        align: AlignItems::Center
                        gap: 6.0
                    }
                    canvas {
                        style: {
                            width: Length::Px(15.0)
                            height: Length::Px(15.0)
                            flex_shrink: 0.0
                        }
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
                    bind_style: icon_btn_style_desk
                    role: A11yRole::Button
                    a11y_label: BTN_LOCALE_A11Y.to_string()
                    on_click: on_toggle_locale_desk
                    canvas {
                        style: {
                            width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                            height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        }
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_globe_desk
                    }
                }
            }
            row {
                node_ref: scheme_btn_desk
                bind_style: icon_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_click: on_toggle_scheme_desk
                canvas {
                    style: {
                        width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_scheme_desk
                }
            }
            row {
                bind_style: icon_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_MODE_A11Y.to_string()
                on_click: on_toggle_mode_desk
                canvas {
                    style: {
                        width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_mode_desk
                }
            }
        }
    };
    let mobile_actions: NodeId = view! {
        row {
            style: {
                gap: SPACE_XS
                align: AlignItems::Center
            }
            row {
                bind_style: icon_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_click: on_open_cmd_mob
                canvas {
                    style: {
                        width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_search_mob
                }
            }
            if has_multi_locales {
                row {
                    node_ref: locale_btn_mob
                    bind_style: icon_btn_style_mob
                    role: A11yRole::Button
                    a11y_label: BTN_LOCALE_A11Y.to_string()
                    on_click: on_toggle_locale_mob
                    canvas {
                        style: {
                            width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                            height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        }
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_globe_mob
                    }
                }
            }
            row {
                node_ref: scheme_btn_mob
                bind_style: icon_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_click: on_toggle_scheme_mob
                canvas {
                    style: {
                        width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_scheme_mob
                }
            }
            row {
                bind_style: icon_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_MODE_A11Y.to_string()
                on_click: on_toggle_mode_mob
                canvas {
                    style: {
                        width: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                        height: Length::Px(DOCS_TOPBAR_ICON_SIZE)
                    }
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_mode_mob
                }
            }
        }
    };
    let bottom_items: Vec<EuvNavItem> = state.bottom_nav_items();
    let home_route_path: String = state.home_route();
    let catalog_open: Signal<bool> = state.get_catalog_drawer_open();
    let bnav_route: Signal<String> =
        Signal::new(if active_route.get_untracked() == home_route_path {
            home_route_path.clone()
        } else {
            DOCS_BNAV_CATALOG_ROUTE.to_string()
        });
    let home_for_bnav: String = home_route_path.clone();
    let home_for_sync: String = home_route_path.clone();
    let home_for_brand: String = home_route_path;
    let vp_for_drawer: Signal<Size> = rctx.get_viewport_size();
    let (bnav_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let picked: String = bnav_route.get();
            if picked == DOCS_BNAV_CATALOG_ROUTE {
                let _: bool = catalog_open.set_if_changed(true);
            } else if picked == home_for_bnav {
                let _: bool = catalog_open.set_if_changed(false);
                if active_route.get_untracked() != home_for_bnav {
                    let _: bool = active_route.set_if_changed(home_for_bnav.clone());
                }
            }
        });
        let _: Effect = Effect::new(move || {
            let cur: String = active_route.get();
            let _: bool = catalog_open.set_if_changed(false);
            let next_tab: String = if cur == home_for_sync {
                home_for_sync.clone()
            } else {
                String::new()
            };
            if bnav_route.get_untracked() != next_tab {
                let _: bool = bnav_route.set_if_changed(next_tab);
            }
        });
        let _: Effect = Effect::new(move || {
            let open_now: bool = catalog_open.get();
            if !open_now && bnav_route.get_untracked() == DOCS_BNAV_CATALOG_ROUTE {
                let cur: String = active_route.get_untracked();
                let _: bool = bnav_route.set_if_changed(cur);
            }
        });
        Effect::new(move || {
            let vp: Size = vp_for_drawer.get();
            if vp.get_width() >= DESKTOP_LAYOUT_BREAKPOINT {
                let _: bool = catalog_open.set_if_changed(false);
            }
        })
    });
    let bottom_nav_opt: Option<NodeId> = if bottom_items.len() >= 2 {
        Some(view! {
            EuvBottomNav {
                items: bottom_items
                active_route: bnav_route
                tokens: tokens
            }
        })
    } else {
        None
    };
    let brand_scene: SceneHandle = rctx.get_scene().clone();
    let on_brand_home = move |_: &UiEvent| {
        let _: bool = catalog_open.set_if_changed(false);
        let _: bool = locale_open.set_if_changed(false);
        let _: bool = scheme_open.set_if_changed(false);
        let _: bool = active_route.set_if_changed(home_for_brand.clone());
        brand_scene.with_write(
            |tree: &mut SceneTree| {
                reset_active_scroll_in_subtree(tree, outlet_node);
            },
            (),
        );
    };
    let mut shell: EuvAppShell = EuvAppShell::new(
        state.get_site().get_title().clone(),
        sidebar_node,
        outlet_node,
        tokens,
    )
    .route(active_route)
    .drawer_open(catalog_open)
    .brand_logo(euv_brand_logo_image())
    .auto_hide_chrome_on_scroll(true)
    .on_brand_click(on_brand_home)
    .top_bar_actions(top_actions)
    .mobile_header_actions(mobile_actions)
    .breadcrumb(breadcrumb_sig)
    .swipe_routes(swipe_routes)
    .theme(state.get_theme().clone())
    .page_padding(page_pad_sig);
    if let Some(bnav) = bottom_nav_opt {
        shell = shell.bottom_nav(bnav);
    }
    state.get_outlet_root().set(outlet_node);
    let scroll_tick_sig: Signal<u64> = state.get_scroll_tick();
    let shell_node: NodeId = shell.mount();
    let hooked_page_scrolls: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let hook_scene: SceneHandle = rctx.get_scene().clone();
    let sync_state: DocsViewerState = state.clone();
    let sync_scene: SceneHandle = rctx.get_scene().clone();
    hook_outlet_page_scrolls(
        &hook_scene,
        outlet_node,
        &hooked_page_scrolls,
        scroll_tick_sig,
    );
    let (scroll_hook_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: String = active_route.get();
            let _: bool = catalog_open.get();
            hook_outlet_page_scrolls(
                &hook_scene,
                outlet_node,
                &hooked_page_scrolls,
                scroll_tick_sig,
            );
            sync_state.get_pending_post_layout_sync().set(true);
            sync_docs_post_layout_positions(&sync_state, &sync_scene);
            notify_frame_needed();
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
    let viewer_root: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
            }
            { shell_node }
            { cmd_modal }
            if let Some(lp) = locale_portal_opt {
                { lp }
            }
            { scheme_portal }
        }
    };
    rctx.on_key(viewer_root, move |ev: &UiEvent| {
        if let UiEventKind::KeyDown(KeyCode::Character(ch), mods) = ev.get_kind()
            && (mods.get_meta() || mods.get_ctrl())
            && (*ch == 'k' || *ch == 'K')
        {
            let _: bool = locale_open.set_if_changed(false);
            let _: bool = scheme_open.set_if_changed(false);
            let _: bool = cmd_open.set_if_changed(true);
        }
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
pub fn mount_docs_viewer(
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
pub fn render_docs_smoke(site: &DocSite, headless: bool) -> Result<FrameStats, PlatformError> {
    render_docs_app(site, headless, false)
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
pub fn render_docs_app(
    site: &DocSite,
    headless: bool,
    interactive: bool,
) -> Result<FrameStats, PlatformError> {
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(DOCS_WINDOW_TITLE.to_string())
        .set_size(DOCS_WINDOW_WIDTH, DOCS_WINDOW_HEIGHT)
        .set_render(RenderConfig::software())
        .set_icon(Some(euv_brand_logo_image()));
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(window_cfg);
    let mut app: App = if headless {
        App::headless(app_cfg)?
    } else {
        App::new(app_cfg)?
    };
    let initial_route: String = site
        .get_pages()
        .first()
        .map(|p: &DocPage| p.get_route().clone())
        .unwrap_or_else(|| "/".to_string());
    let active_route: Signal<String> = Signal::new(initial_route);
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(active_feature_scheme(), ThemeMode::Light);
    let state: DocsViewerState =
        DocsViewerState::new(site.clone(), active_route, search_query, tokens);
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let limit: Option<u64> = if interactive && !headless {
        None
    } else {
        Some(1)
    };
    app.run_frames(limit)
}

/// Resolves a candidate path or locale-prefixed path against `site` pages, normalizing duplicate slashes and `.html` suffixes.
///
/// # Arguments
///
/// - `&DocSite` - Loaded documentation site.
/// - `&str` - Raw path fragment or URL pathname candidate.
///
/// # Returns
///
/// - `Option<String>` - Matching canonical page route when found.
fn resolve_docs_candidate_path(site: &DocSite, raw_path: &str) -> Option<String> {
    let without_query: &str = raw_path.split(['?', '#']).next().unwrap_or("").trim();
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
    let candidate: String = if normalized_segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", normalized_segments.join("/"))
    };
    if let Some(found) = site.resolve_readable_route(&candidate) {
        return Some(found);
    }
    if let Some(first_seg) = normalized_segments.first() {
        let active_locale: &str = site.get_locale_prefix().trim_matches('/');
        let matches_builtin: bool = DOCS_KNOWN_LOCALE_SEGMENTS
            .iter()
            .any(|loc: &&str| loc.eq_ignore_ascii_case(first_seg));
        let matches_active: bool =
            !active_locale.is_empty() && active_locale.eq_ignore_ascii_case(first_seg);
        let matches_configured: bool = site.get_locales().iter().any(|loc: &DocLocaleConfig| {
            let dir_match: bool = loc.get_dir().eq_ignore_ascii_case(first_seg);
            let pref_match: bool = loc
                .get_prefix()
                .trim_matches('/')
                .eq_ignore_ascii_case(first_seg);
            dir_match || pref_match
        });
        let is_known_locale: bool = [matches_builtin, matches_active, matches_configured]
            .into_iter()
            .any(|matched: bool| matched);
        if is_known_locale {
            let rest: &[String] = &normalized_segments[1..];
            let stripped: String = if rest.is_empty() {
                "/".to_string()
            } else {
                format!("/{}", rest.join("/"))
            };
            if let Some(found) = site.resolve_readable_route(&stripped) {
                return Some(found);
            }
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
pub fn normalize_docs_history_target(
    site: &DocSite,
    raw_hash: &str,
    raw_pathname: &str,
) -> (String, Option<String>) {
    let default_route: String = site
        .find_by_route("/")
        .or_else(|| site.get_pages().first())
        .map(|p: &DocPage| p.get_route().clone())
        .unwrap_or_else(|| "/".to_string());
    let path_fallback: String =
        resolve_docs_candidate_path(site, raw_pathname).unwrap_or_else(|| default_route.clone());
    let trimmed_hash: &str = raw_hash.trim().trim_start_matches('#').trim();
    if trimmed_hash.is_empty() {
        return (path_fallback, None);
    }
    if trimmed_hash.starts_with('/') {
        let (route_part, anchor_raw): (&str, Option<&str>) = match trimmed_hash.split_once('#') {
            Some((r, a)) => (r, Some(a)),
            None => (trimmed_hash, None),
        };
        let anchor: Option<String> = anchor_raw
            .map(str::trim)
            .filter(|a: &&str| !a.is_empty())
            .map(str::to_string);
        if route_part.trim_matches('/').is_empty() {
            return (path_fallback, anchor);
        }
        if let Some(found) = resolve_docs_candidate_path(site, route_part) {
            return (found, anchor);
        }
        return (default_route, None);
    }
    let (head_part, anchor_raw): (&str, Option<&str>) = match trimmed_hash.split_once('#') {
        Some((h, a)) => (h, Some(a)),
        None => (trimmed_hash, None),
    };
    let tail_anchor: Option<String> = anchor_raw
        .map(str::trim)
        .filter(|a: &&str| !a.is_empty())
        .map(str::to_string);
    if head_part.contains('/') {
        if let Some(found) = resolve_docs_candidate_path(site, head_part) {
            return (found, tail_anchor);
        }
        return (default_route, None);
    }
    (path_fallback, Some(head_part.to_string()))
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
pub fn apply_docs_history_navigation(
    app: &mut App,
    state: &DocsViewerState,
    raw_hash: &str,
    raw_pathname: &str,
) -> String {
    let (target_route, anchor): (String, Option<String>) =
        normalize_docs_history_target(state.get_site(), raw_hash, raw_pathname);
    let _: usize = EuvOverlayStack::dismiss_all();
    let _: bool = state.get_cmd_open().set_if_changed(false);
    if app.is_immersive_fullscreen() || is_fullscreen_active() || EuvOverlayStack::has_fullscreen()
    {
        let _: usize = sync_external_fullscreen_exit();
        app.set_immersive_fullscreen(false);
    }
    let _: bool = state
        .get_active_route()
        .set_if_changed(target_route.clone());
    let resolved_slug: String = anchor.clone().unwrap_or_else(|| {
        state
            .get_site()
            .find_by_route(&target_route)
            .and_then(|p: &DocPage| p.get_toc().first())
            .map(|it: &DocTocItem| it.get_slug().clone())
            .unwrap_or_default()
    });
    let _: bool = state.get_active_toc_slug().set_if_changed(resolved_slug);
    let _: bool = state.get_pending_anchor_scroll().set_if_changed(anchor);
    state.get_pending_post_layout_sync().set(true);
    target_route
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
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        if let Ok(mut borrow) = slot.try_borrow_mut()
            && let Some((app, state)) = borrow.as_mut()
        {
            let _: String = apply_docs_history_navigation(app, state, &raw_hash, &raw_pathname);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            state.get_pending_post_layout_sync().set(false);
            state.sync_post_layout_positions(app.get_scene());
            let _: Result<FrameStats, PlatformError> = app.step_frame();
        }
    });
    WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev_guard));
}

/// Extracts plain UTF-8 clipboard text from a browser `paste` DOM event.
///
/// # Arguments
///
/// - `&web_sys::Event` - Browser DOM `paste` event.
///
/// # Returns
///
/// - `Option<String>` - Non-empty pasted text when available.
#[cfg(target_arch = "wasm32")]
fn web_docs_extract_paste_text(ev: &web_sys::Event) -> Option<String> {
    let data: JsValue =
        Reflect::get(ev.as_ref(), &JsValue::from_str(WEB_PROP_CLIPBOARD_DATA)).ok()?;
    if data.is_null() || data.is_undefined() {
        return None;
    }
    let get_fn_val: JsValue = Reflect::get(&data, &JsValue::from_str(WEB_PROP_GET_DATA)).ok()?;
    let get_fn: Function = get_fn_val.dyn_into::<Function>().ok()?;
    let result: JsValue = get_fn
        .call1(&data, &JsValue::from_str(WEB_MIME_TEXT_PLAIN))
        .ok()?;
    result.as_string().filter(|s: &String| !s.is_empty())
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
    .map(|v: JsValue| !v.is_null() && !v.is_undefined())
    .unwrap_or(false)
}

/// Attaches browser `popstate`, `hashchange`, `pageshow`, `blur`, `touchcancel`, `paste`, `fullscreenchange`, and color-scheme listeners once for the docs viewer.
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
    let win_hist: Window = win.clone();
    let on_history: Closure<dyn FnMut(web_sys::Event)> =
        Closure::wrap(Box::new(move |_: web_sys::Event| {
            web_docs_sync_from_browser_history(&win_hist);
        }) as Box<dyn FnMut(web_sys::Event)>);
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_POP_STATE,
        on_history.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_HASH_CHANGE,
        on_history.as_ref().unchecked_ref(),
    ));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_PAGE_SHOW,
        on_history.as_ref().unchecked_ref(),
    ));
    on_history.forget();
    let on_cancel: Closure<dyn FnMut(web_sys::Event)> =
        Closure::wrap(Box::new(move |_: web_sys::Event| {
            WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
                if let Ok(mut borrow) = slot.try_borrow_mut()
                    && let Some((app, _)) = borrow.as_mut()
                {
                    let wid: WindowId = app.get_window_state().get_id();
                    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
                    let _: Result<FrameStats, PlatformError> = app.step_frame();
                }
            });
        }) as Box<dyn FnMut(web_sys::Event)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_BLUR, on_cancel.as_ref().unchecked_ref()));
    drop(win.add_event_listener_with_callback(
        WEB_EVENT_TOUCH_CANCEL,
        on_cancel.as_ref().unchecked_ref(),
    ));
    on_cancel.forget();
    let on_paste: Closure<dyn FnMut(web_sys::Event)> =
        Closure::wrap(Box::new(move |ev: web_sys::Event| {
            if let Some(pasted) = web_docs_extract_paste_text(&ev) {
                ev.prevent_default();
                WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut()
                        && let Some((app, _)) = borrow.as_mut()
                    {
                        let wid: WindowId = app.get_window_state().get_id();
                        app.dispatch_window_event(WindowEvent::TextInput(wid, pasted));
                        let _: Result<FrameStats, PlatformError> = app.step_frame();
                    }
                });
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
    drop(win.add_event_listener_with_callback(WEB_EVENT_PASTE, on_paste.as_ref().unchecked_ref()));
    on_paste.forget();
    if let Some(doc) = win.document() {
        let doc_fs: Document = doc.clone();
        let on_fs: Closure<dyn FnMut(web_sys::Event)> =
            Closure::wrap(Box::new(move |_: web_sys::Event| {
                if !web_docs_doc_is_fullscreen(&doc_fs) {
                    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
                        if let Ok(mut borrow) = slot.try_borrow_mut()
                            && let Some((app, _)) = borrow.as_mut()
                            && (app.is_immersive_fullscreen()
                                || is_fullscreen_active()
                                || EuvOverlayStack::has_fullscreen())
                        {
                            let _: usize = sync_external_fullscreen_exit();
                            app.set_immersive_fullscreen(false);
                            let wid: WindowId = app.get_window_state().get_id();
                            let measured: SafeAreaInsets = web_query_safe_area_insets();
                            app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, measured));
                            let _: Result<FrameStats, PlatformError> = app.step_frame();
                        }
                    });
                }
            }) as Box<dyn FnMut(web_sys::Event)>);
        drop(doc.add_event_listener_with_callback(
            WEB_EVENT_FULLSCREEN_CHANGE,
            on_fs.as_ref().unchecked_ref(),
        ));
        drop(doc.add_event_listener_with_callback(
            WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE,
            on_fs.as_ref().unchecked_ref(),
        ));
        on_fs.forget();
    }
    if let Ok(Some(mql)) = win.match_media(WEB_MEDIA_PREFERS_DARK) {
        let mql_cb: MediaQueryList = mql.clone();
        let on_theme: Closure<dyn FnMut(web_sys::Event)> =
            Closure::wrap(Box::new(move |_: web_sys::Event| {
                let next_theme: ThemeMode = if mql_cb.matches() {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
                    if let Ok(mut borrow) = slot.try_borrow_mut()
                        && let Some((app, _)) = borrow.as_mut()
                    {
                        let wid: WindowId = app.get_window_state().get_id();
                        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, next_theme));
                        let _: Result<FrameStats, PlatformError> = app.step_frame();
                    }
                });
            }) as Box<dyn FnMut(web_sys::Event)>);
        drop(
            mql.add_event_listener_with_callback(
                WEB_EVENT_CHANGE,
                on_theme.as_ref().unchecked_ref(),
            ),
        );
        on_theme.forget();
    }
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
pub fn boot_wasm_docs_bundle(bundle_json: &str) -> u64 {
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
pub fn boot_wasm_docs_compressed_bundle(shell_json: &str, compressed_bodies: &[u8]) -> u64 {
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
    reset_reactive_runtime();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let mut window_cfg: WindowConfig = WindowConfig::default();
    window_cfg
        .set_title(format!("{} · {EUV_DOCS_RELEASE_MARKER}", site.get_title()))
        .set_size(DOCS_WINDOW_WIDTH, DOCS_WINDOW_HEIGHT)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(window_cfg);
    let mut app: App = match App::new(app_cfg) {
        Ok(a) => a,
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
            .map(|p: &DocPage| p.get_route().clone())
            .unwrap_or_else(|| "/".to_string());
        (fallback, None)
    };
    let active_route: Signal<String> = Signal::new(initial_route);
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(active_feature_scheme(), ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(site, active_route, search_query, tokens);
    if let Some(anchor) = initial_anchor {
        let _: bool = state.get_active_toc_slug().set_if_changed(anchor.clone());
        let _: bool = state
            .get_pending_anchor_scroll()
            .set_if_changed(Some(anchor));
    }
    let has_home: bool = state
        .get_site()
        .get_pages()
        .iter()
        .any(|p: &DocPage| p.get_is_home());
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let route_watch: Signal<String> = state.get_active_route();
    let site_watch: Rc<DocSite> = state.get_site().clone();
    let (hash_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let r: String = route_watch.get();
            if WEB_DOCS_SYNCING_FROM_HISTORY.with(Cell::get) {
                return;
            }
            if let Some(win) = window() {
                let raw_hash: String = win.location().hash().unwrap_or_default();
                let raw_pathname: String = win.location().pathname().unwrap_or_default();
                let (cur_route, _): (String, Option<String>) =
                    normalize_docs_history_target(&site_watch, &raw_hash, &raw_pathname);
                if cur_route != r {
                    let target_hash: String = format!("#{r}");
                    let _: Result<(), JsValue> = win.location().set_hash(&target_hash);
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
        trigger_wasm_catalog_fetch(&fetch_state);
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
pub fn wasm_docs_render_route(route: &str) -> u64 {
    let prev_guard: bool =
        WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.replace(true));
    let raw_pathname: String = window()
        .and_then(|win: Window| win.location().pathname().ok())
        .unwrap_or_default();
    let frame_hash: u64 =
        WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
            let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut()
            {
                Ok(guard) => guard,
                Err(_) => return 0,
            };
            let Some((app, state)) = borrow.as_mut() else {
                return 0;
            };
            let _: String = apply_docs_history_navigation(app, state, route, &raw_pathname);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            state.get_pending_post_layout_sync().set(false);
            state.sync_post_layout_positions(app.get_scene());
            app.step_frame()
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0)
        });
    WEB_DOCS_SYNCING_FROM_HISTORY.with(|flag: &Cell<bool>| flag.set(prev_guard));
    frame_hash
}

/// Dispatches a browser pointer move event into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_pointer_move(x: f32, y: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer press event into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_pointer_down(x: f32, y: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(x, y)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer release event into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate inside the canvas.
/// - `f32` - Logical Y coordinate inside the canvas.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_pointer_up(x: f32, y: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(x, y)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser pointer event (`0=move`, `1=down`, `2=up`, `3=cancel`) with full touch/mouse device metadata into the running WebAssembly documentation viewer.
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
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_pointer_event(
    kind: u8,
    pointer_id: u32,
    is_touch: bool,
    x: f32,
    y: f32,
    pressure: f32,
) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        let pid: u64 = u64::from(pointer_id);
        let device: PointerDevice = if is_touch {
            PointerDevice::Touch
        } else {
            PointerDevice::Mouse
        };
        let ptr: PointerEvent = PointerEvent::new(
            pid,
            device,
            Point::new(x, y),
            PointerButton::Primary,
            pressure.clamp(0.0, 1.0),
            Modifiers::default(),
        );
        match kind {
            1 => app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr)),
            2 => app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr)),
            3 => app.dispatch_window_event(WindowEvent::PointerCancel(wid, pid)),
            _ => app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr)),
        }
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser wheel scroll delta into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `f32` - Horizontal scroll delta.
/// - `f32` - Vertical scroll delta.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_scroll(dx: f32, dy: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser wheel scroll delta anchored at logical pointer `(x, y)` so scrolling over any container works immediately.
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
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_scroll_at(x: f32, y: f32, dx: f32, dy: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Re-queries real browser CSS `env(safe-area-inset-*)` values and dispatches `WindowEvent::SafeAreaChanged` only when insets actually change.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_sync_safe_area() -> u64 {
    let measured: SafeAreaInsets = web_query_safe_area_insets();
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let effective: SafeAreaInsets = if app.is_immersive_fullscreen() {
            SafeAreaInsets::default()
        } else {
            measured
        };
        let current: SafeAreaInsets = app.get_context().get_safe_area().get_untracked();
        if current == effective {
            return app.get_renderer().get_last_stats().get_frame_hash();
        }
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, effective));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Dispatches a browser keyboard event with full modifier flags into the running WebAssembly documentation viewer.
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
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_key_down_mods(key: &str, ctrl: bool, shift: bool, alt: bool, meta: bool) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        let code: KeyCode = match key {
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
        };
        let mods: Modifiers = Modifiers::new(shift, ctrl, alt, meta);
        app.dispatch_window_event(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, false)));
        if !ctrl && !alt && !meta && key.chars().count() == 1 {
            app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
        }
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Copies and returns the currently selected text from the running WebAssembly documentation viewer (`""` when nothing is selected).
///
/// # Returns
///
/// - `String` - Selected UTF-8 text copied to the clipboard, or empty string.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_copy_selected() -> String {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return String::new(),
        };
        let Some((app, _)) = borrow.as_mut() else {
            return String::new();
        };
        app.copy_selection()
            .or_else(|| app.get_scene().get_selected_text())
            .unwrap_or_default()
    })
}

/// Dispatches UTF-8 text input (including composed IME/CJK text) into the running WebAssembly documentation viewer and renders immediately.
///
/// # Arguments
///
/// - `&str` - Composed or typed UTF-8 text string.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_text_input(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
}

/// Returns `true` when the running WebAssembly documentation viewer currently has a focused `NodeKind::Input` text field.
///
/// # Returns
///
/// - `bool` - Whether an interactive text input (for example Search modal or Password gate) currently holds focus.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn wasm_docs_has_focused_input() -> bool {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let borrow: Ref<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow() {
            Ok(guard) => guard,
            Err(_) => return false,
        };
        let Some((app, _)) = borrow.as_ref() else {
            return false;
        };
        app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|id: NodeId| tree.get_node(id))
                    .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Input(_)))
            },
            false,
        )
    })
}

/// Dispatches a browser keyboard event into the running WebAssembly documentation viewer.
///
/// # Arguments
///
/// - `&str` - DOM `KeyboardEvent.key` string.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_key_down(key: &str) -> u64 {
    wasm_docs_key_down_mods(key, false, false, false, false)
}

/// Advances animations or repaints the running WebAssembly documentation viewer whenever animations or async image/data loads dirty the scene.
///
/// # Arguments
///
/// - `f32` - Elapsed seconds since the previous animation frame.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_tick(dt_secs: f32) -> u64 {
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        let needs_post_sync: bool = state.get_pending_post_layout_sync().replace(false);
        if needs_post_sync {
            let _: Result<FrameStats, PlatformError> = app.step_game_frame(dt_secs.max(0.0));
            state.sync_post_layout_positions(app.get_scene());
            return app
                .step_game_frame(0.0)
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
        }
        if dt_secs <= 0.0 || app.has_active_animations() || take_frame_needed() {
            return app
                .step_game_frame(dt_secs.max(0.0))
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
        }
        app.get_renderer().get_last_stats().get_frame_hash()
    })
}

/// Resizes the WebAssembly documentation viewer canvas and logical viewport immediately from CSS pixels and `dpr`, delegating to exact physical pixel synchronization.
///
/// # Arguments
///
/// - `u32` - Logical viewport width in CSS pixels.
/// - `u32` - Logical viewport height in CSS pixels.
/// - `f32` - Active browser `window.devicePixelRatio`.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_resize(width: u32, height: u32, dpr: f32) -> u64 {
    let w: u32 = width.max(64);
    let h: u32 = height.max(64);
    let scale: f32 = if dpr.is_finite() && dpr > 0.0 {
        dpr.clamp(0.5, 6.0)
    } else {
        1.0
    };
    let phys_w: u32 = ((w as f64) * (scale as f64)).round().clamp(64.0, 8192.0) as u32;
    let phys_h: u32 = ((h as f64) * (scale as f64)).round().clamp(64.0, 8192.0) as u32;
    wasm_docs_resize_physical(phys_w, phys_h, scale)
}

/// Resizes the active WebAssembly documentation canvas and `App` to exact compositor physical pixels `(phys_w, phys_h)` at `dpr` and re-renders.
///
/// # Arguments
///
/// - `u32` - Exact physical surface width in device pixels.
/// - `u32` - Exact physical surface height in device pixels.
/// - `f32` - Active browser `window.devicePixelRatio`.
///
/// # Returns
///
/// - `u64` - Rendered frame hash.
#[cfg(target_arch = "wasm32")]
pub fn wasm_docs_resize_physical(phys_w: u32, phys_h: u32, dpr: f32) -> u64 {
    let measured_safe: SafeAreaInsets = web_query_safe_area_insets();
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, state)) = borrow.as_mut() else {
            return 0;
        };
        let scale: f32 = if dpr.is_finite() && dpr > 0.0 {
            dpr.clamp(0.5, 6.0)
        } else {
            1.0
        };
        let pw: u32 = phys_w.clamp(64, 8192);
        let ph: u32 = phys_h.clamp(64, 8192);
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
        let first_hash: u64 = app
            .step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0);
        state.get_pending_post_layout_sync().set(false);
        state.sync_post_layout_positions(app.get_scene());
        let final_hash: u64 = app
            .step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(first_hash);
        notify_frame_needed();
        final_hash
    })
}
