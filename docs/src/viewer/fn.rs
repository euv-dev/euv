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
    let expected_count: Option<u64> = val.get(DOCS_CATALOG_FIELD_COUNT).and_then(Value::as_u64);
    let arr: &[Value] = if let Some(list) = val.as_array() {
        list.as_slice()
    } else if let Some(list) = val.get(DOCS_CATALOG_FIELD_ITEMS).and_then(Value::as_array) {
        list.as_slice()
    } else if let Some(list) = val
        .get(DOCS_CATALOG_FIELD_ARTIFACTS)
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
            .and_then(Value::as_u64)
            .ok_or_else(|| DOCS_CATALOG_ERR_SHAPE.to_string())?;
        let total_bytes: u64 = entry
            .get(DOCS_CATALOG_FIELD_BYTES)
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
            let on_open_art = move |_: &UiEvent| {
                #[cfg(target_arch = "wasm32")]
                open_browser_url(&open_href, true);
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let _: &str = open_href.as_str();
                }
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
            let card_node: NodeId = view! {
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
                        EuvButton {
                            label: DOCS_CATALOG_OPEN_BTN.to_string()
                            tokens: live_tok
                            on_click: on_open_art
                        }
                    }
                    EuvCollapsible {
                        open: sha_open_sig
                        title: "SHA-256".to_string()
                        content: sha_body
                        tokens: live_tok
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

/// Draws a precision Lucide / SF-Symbols style hollow Sun vector icon on a normalized 24×24 optical box.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_sun_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 24.0;
    let sw: f32 = (1.75 * u).clamp(1.25, 2.2);
    let cx: f32 = ox + 12.0 * u;
    let cy: f32 = oy + 12.0 * u;
    let r: f32 = 4.2 * u;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(r),
        border: Border::new(sw, color),
    });
    let r_in: f32 = 7.0 * u;
    let r_out: f32 = 9.4 * u;
    for i in 0..8usize {
        let angle: f32 = (i as f32) * (TAU / 8.0);
        let cos_a: f32 = angle.cos();
        let sin_a: f32 = angle.sin();
        dl.push(DrawCommand::Line {
            from: Point::new(cx + cos_a * r_in, cy + sin_a * r_in),
            to: Point::new(cx + cos_a * r_out, cy + sin_a * r_out),
            color,
            width: sw,
        });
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
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 24.0;
    let sw: f32 = (1.75 * u).clamp(1.25, 2.2);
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
    dl.push(DrawCommand::Line {
        from: Point::new(sx - s_arm, sy),
        to: Point::new(sx + s_arm, sy),
        color,
        width: s_sw,
    });
    dl.push(DrawCommand::Line {
        from: Point::new(sx, sy - s_arm),
        to: Point::new(sx, sy + s_arm),
        color,
        width: s_sw,
    });
}

/// Draws a precision Lucide-style 8-tooth gear vector icon with smooth crowns and concentric center ring on a 24×24 optical box.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
fn draw_docs_gear_icon(bounds: Rect, dl: &mut DisplayList, color: Color) {
    let w: f32 = bounds.get_width().max(8.0);
    let h: f32 = bounds.get_height().max(8.0);
    let side: f32 = w.min(h);
    let ox: f32 = bounds.get_x() + (w - side) * 0.5;
    let oy: f32 = bounds.get_y() + (h - side) * 0.5;
    let u: f32 = side / 24.0;
    let sw: f32 = (1.75 * u).clamp(1.25, 2.2);
    let cx: f32 = ox + 12.0 * u;
    let cy: f32 = oy + 12.0 * u;
    let r_hole: f32 = 3.1 * u;
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - r_hole, cy - r_hole, r_hole * 2.0, r_hole * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(r_hole),
        border: Border::new(sw, color),
    });
    let r_valley: f32 = 6.5 * u;
    let r_crown: f32 = 9.2 * u;
    let teeth: usize = 8;
    let samples: usize = teeth * 8;
    let mut prev: Option<Point> = None;
    let mut first: Option<Point> = None;
    for s in 0..samples {
        let a: f32 = (s as f32) * (TAU / (samples as f32)) - FRAC_PI_2;
        let wave: f32 = ((teeth as f32) * (a + FRAC_PI_2)).cos();
        let shaped: f32 = (wave * 1.45).clamp(-1.0, 1.0);
        let t: f32 = (shaped + 1.0) * 0.5;
        let rad: f32 = r_valley + (r_crown - r_valley) * t;
        let cur: Point = Point::new(cx + a.cos() * rad, cy + a.sin() * rad);
        if let Some(p) = prev {
            dl.push(DrawCommand::Line {
                from: p,
                to: cur,
                color,
                width: sw,
            });
        } else {
            first = Some(cur);
        }
        prev = Some(cur);
    }
    if let (Some(p), Some(f)) = (prev, first) {
        dl.push(DrawCommand::Line {
            from: p,
            to: f,
            color,
            width: sw,
        });
    }
}

/// Renders the site footer row with localized MIT license attribution followed inline directly by `footer_items` (such as ICP filing numbers) in a single unified row.
///
/// # Arguments
///
/// - `&DocSite` - Documentation site containing footer text and `footer_items`.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted footer container handle.
pub fn mount_docs_footer(site: &DocSite, tokens: ThemeTokens) -> NodeId {
    let p: ThemePalette = tokens.get_palette();
    let license_text: String = if site.get_footer().trim().is_empty() {
        DOCS_DEFAULT_FOOTER.to_string()
    } else {
        site.get_footer().trim().to_string()
    };
    let footer_link: String = site.get_footer_link().trim().to_string();
    let asset_base: String = asset_base_for_locale_prefix(site.get_locale_prefix().as_str());
    let mut row_children: Vec<NodeId> = Vec::with_capacity(site.get_footer_items().len() * 2 + 3);
    if !footer_link.is_empty() {
        let link_target: String = footer_link.clone();
        let on_click_license = move |_: &UiEvent| {
            #[cfg(target_arch = "wasm32")]
            open_browser_url(&link_target, true);
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _: &str = link_target.as_str();
            }
        };
        row_children.push(view! {
            row {
                style: {
                    align: AlignItems::Center
                    cursor: CursorIcon::Pointer
                }
                role: A11yRole::Link
                a11y_label: license_text.clone()
                on_click: on_click_license
                text {
                    style: {
                        font_size: 12.0
                        color: p.get_muted_foreground()
                        selectable: true
                    }
                    { license_text }
                }
            }
        });
    } else {
        row_children.push(view! {
            text {
                style: {
                    font_size: 12.0
                    color: p.get_muted_foreground()
                    selectable: true
                }
                { license_text }
            }
        });
    }
    for item in site.get_footer_items().iter() {
        let label: String = item.get_text().trim().to_string();
        if label.is_empty() {
            continue;
        }
        row_children.push(view! {
            text {
                style: {
                    font_size: 12.0
                    color: p.get_muted_foreground()
                }
                { DOCS_FOOTER_SEP }
            }
        });
        let target_url: String = item.get_link().trim().to_string();
        let icon_url: String = item.get_icon().trim().to_string();
        let a11y_txt: String = if item.get_alt().trim().is_empty() {
            label.clone()
        } else {
            format!("{} ({})", label, item.get_alt().trim())
        };
        let has_icon: bool = !icon_url.is_empty();
        let icon_node_opt: Option<NodeId> = if has_icon {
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
        let on_click_item = move |_: &UiEvent| {
            #[cfg(target_arch = "wasm32")]
            if !target_url.is_empty() {
                open_browser_url(&target_url, true);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _: &str = target_url.as_str();
            }
        };
        row_children.push(view! {
            row {
                style: {
                    align: AlignItems::Center
                    gap: SPACE_XS
                    cursor: CursorIcon::Pointer
                }
                role: A11yRole::Link
                a11y_label: a11y_txt
                on_click: on_click_item
                if let Some(ic) = icon_node_opt {
                    { ic }
                }
                text {
                    style: {
                        font_size: 12.0
                        color: p.get_primary()
                        selectable: true
                    }
                    { label }
                }
            }
        });
    }
    row_children.push(view! {
        text {
            style: {
                font_size: 12.0
                color: p.get_muted_foreground()
            }
            { format!("{DOCS_FOOTER_SEP}{EUV_DOCS_RELEASE_MARKER}") }
        }
    });
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_SM
                padding: Edges::new(SPACE_MD, 0.0, SPACE_SM, 0.0)
            }
            EuvDivider {
                tokens: tokens
            }
            row {
                style: {
                    width: Length::Percent(100.0)
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Center
                    gap: 4.0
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
            let link_url: String = feat.get_link().clone();
            let site_c: Rc<DocSite> = Rc::clone(state.get_site());
            let route_sig: Signal<String> = state.get_active_route();
            let toc_sig: Signal<String> = state.get_active_toc_slug();
            let on_open_feat = move |_: &UiEvent| {
                navigate_doc_href(&link_url, &site_c, route_sig, toc_sig);
            };
            let has_link: bool = !feat.get_link().trim().is_empty();
            view! {
                EuvCard {
                    title: feat.get_title().clone()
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
                    if has_link {
                        EuvButton {
                            label: DOCS_CATALOG_OPEN_BTN.to_string()
                            variant: EuvButtonVariant::Ghost
                            tokens: tokens
                            on_click: on_open_feat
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
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_LG
            }
            EuvCard {
                title: hero_title
                subtitle: hero_sub
                tokens: tokens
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

/// Renders a standard documentation article page purely from `euv-ui` components (`EuvBreadcrumb`, `EuvDocMetaBar`, `EuvHeader`, `EuvDocToc`, `EuvMarkdown`, `EuvDivider`, `EuvDocPager`, `EuvFooter`).
///
/// # Arguments
///
/// - `&DocPage` - Documentation page to render.
/// - `&DocsViewerState` - Shared reactive viewer state for route, TOC, and pager interactivity.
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
    let toc_slug_sig: Signal<String> = state.get_active_toc_slug();
    let toc_node_opt: Option<NodeId> = if toc_items.is_empty() {
        None
    } else {
        let toc_click_sig: Signal<String> = toc_slug_sig;
        Some(
            EuvDocToc::new(toc_items, toc_slug_sig, tokens)
                .title(state.get_site().resolved_toc_label())
                .on_select(move |slug: &str| {
                    let _: bool = toc_click_sig.set_if_changed(slug.to_string());
                })
                .mount(),
        )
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
    let footer_node: NodeId = mount_docs_footer(state.get_site(), tokens);
    let doc_main_col: NodeId = view! {
        column {
            style: {
                flex_grow: 1.0
                flex_shrink: 1.0
                min_width: Length::Px(0.0)
                width: Length::Percent(100.0)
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
    let Some(toc_node) = toc_node_opt else {
        return doc_main_col;
    };
    let ctx: Context = current_context();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let mut wide_row_node: NodeId = NodeId::default();
    let mut inline_toc_host: NodeId = NodeId::default();
    let mut right_toc_host: NodeId = NodeId::default();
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
                    display: Display::None
                }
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
                        display: Display::None
                    }
                }
            }
        }
    };
    let scene_toc: SceneHandle = ctx.get_scene().clone();
    let (toc_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let vp: Size = vp_sig.get();
            let is_wide: bool = vp.get_width() >= DOCS_WIDE_TOC_BREAKPOINT;
            scene_toc.with_write(
                |tree: &mut SceneTree| {
                    let target_host: NodeId = if is_wide {
                        right_toc_host
                    } else {
                        inline_toc_host
                    };
                    let cur_parent: Option<NodeId> =
                        tree.get_node(toc_node).and_then(SceneNode::parent_id);
                    if cur_parent != Some(target_host) {
                        tree.append_child(target_host, toc_node);
                    }
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    let dirty_mask: u16 = dirty_l | DIRTY_PAINT;
                    if let Some(n) = tree.get_node_mut(right_toc_host) {
                        n.get_mut_style().get_mut_layout().set_display(if is_wide {
                            Display::Flex
                        } else {
                            Display::None
                        });
                        tree.mark_dirty(right_toc_host, dirty_mask);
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

/// Mounts the full showcase-parity reactive documentation shell (`EuvAppShell`, `EuvRouter` `PageRetention::Freeze`, live search, `EuvCommand` modal, 17-scheme theme controls, `EuvDocSectionNav`, and mobile `EuvBottomNav`).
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
    let search_query: Signal<String> = state.get_search_query();
    let cmd_open: Signal<bool> = state.get_cmd_open();
    let cmd_query: Signal<String> = state.get_cmd_query();
    let all_pages: &[DocPage] = state.get_site().get_pages().as_slice();
    let mut cmd_routes: Vec<String> = Vec::with_capacity(all_pages.len());
    let mut cmd_items: Vec<String> = Vec::with_capacity(all_pages.len() + 2);
    for page in all_pages.iter() {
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
    let rctx: Context = current_context();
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
    let total_visible: usize = swipe_routes.len();
    let sidebar_state: DocsViewerState = state.clone();
    let build_sidebar_nav = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let q: String = search_query.get();
        let (matched_count, groups): (usize, Vec<EuvDocSectionGroup>) =
            sidebar_state.filtered_section_groups(&q);
        let badge_lbl: String = format!("{matched_count} / {total_visible}");
        let mut nodes: Vec<NodeId> = Vec::with_capacity(2);
        if !q.trim().is_empty() {
            nodes.push(view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                    }
                    EuvBadge {
                        label: badge_lbl
                        tone: if matched_count > 0 {
                            EuvTone::Primary
                        } else {
                            EuvTone::Warning
                        }
                        tokens: live_tok
                    }
                }
            });
        }
        if groups.is_empty() {
            nodes.push(view! {
                EuvEmpty {
                    title: EMPTY_SEARCH_TITLE.to_string()
                    description: EMPTY_SEARCH_DESC.to_string()
                    tokens: live_tok
                }
            });
        } else {
            nodes.push(view! {
                EuvDocSectionNav {
                    groups: groups
                    active_route: active_route
                    tokens: live_tok
                }
            });
        }
        nodes
    };
    let sidebar_node: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_SM
            }
            EuvInput {
                value: search_query
                placeholder: SEARCH_PLACEHOLDER.to_string()
                tokens: tokens
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                bind_children: build_sidebar_nav
            }
        }
    };
    let theme_mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let icon_btn_style_desk = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live_tok.get_palette();
        let live_g: ThemeGeometry = live_tok.get_geometry();
        Style::default()
            .row()
            .width(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
            .height(Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT))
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
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .background(live_p.get_background())
            .border(live_g.get_border_width(), live_p.get_border())
            .radius(live_g.get_radius_md())
            .cursor(CursorIcon::Pointer)
    };
    let paint_search_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_euv_icon(EuvIconName::Search, bounds, dl, live_p.get_foreground());
    };
    let paint_search_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_euv_icon(EuvIconName::Search, bounds, dl, live_p.get_foreground());
    };
    let paint_scheme_desk = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_gear_icon(bounds, dl, live_p.get_primary());
    };
    let paint_scheme_mob = move |bounds: Rect, dl: &mut DisplayList| {
        let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
        draw_docs_gear_icon(bounds, dl, live_p.get_primary());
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
    let st_scheme_desk: DocsViewerState = state.clone();
    let st_scheme_mob: DocsViewerState = state.clone();
    let st_mode_desk: DocsViewerState = state.clone();
    let st_mode_mob: DocsViewerState = state.clone();
    let on_open_cmd_desk = move |_: &UiEvent| {
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_open_cmd_mob = move |_: &UiEvent| {
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_next_scheme_desk = move |_: &UiEvent| {
        st_scheme_desk.next_scheme();
    };
    let on_next_scheme_mob = move |_: &UiEvent| {
        st_scheme_mob.next_scheme();
    };
    let on_toggle_mode_desk = move |_: &UiEvent| {
        st_mode_desk.toggle_theme_mode();
    };
    let on_toggle_mode_mob = move |_: &UiEvent| {
        st_mode_mob.toggle_theme_mode();
    };
    let locale_buttons: Vec<NodeId> = if state.get_site().get_locales().len() > 1 {
        let active_prefix: &str = state.get_site().get_locale_prefix().as_str();
        state
            .get_site()
            .get_locales()
            .iter()
            .map(|loc: &DocLocaleConfig| {
                let prefix_url: String =
                    resolve_locale_switch_href(active_prefix, loc.get_prefix().as_str());
                let is_cur: bool = loc.get_prefix().as_str() == active_prefix;
                let short_lbl: String = loc.get_dir().to_ascii_uppercase();
                let on_switch_loc = move |_: &UiEvent| {
                    #[cfg(target_arch = "wasm32")]
                    open_browser_url(&prefix_url, false);
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _: &str = prefix_url.as_str();
                    }
                };
                view! {
                    EuvButton {
                        label: short_lbl
                        variant: if is_cur {
                            EuvButtonVariant::Primary
                        } else {
                            EuvButtonVariant::Ghost
                        }
                        tokens: tokens
                        on_click: on_switch_loc
                    }
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let top_actions: NodeId = view! {
        row {
            style: {
                gap: SPACE_XS
                align: AlignItems::Center
            }
            ..locale_buttons
            row {
                bind_style: icon_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_click: on_open_cmd_desk
                canvas {
                    style: {
                        width: Length::Px(15.0)
                        height: Length::Px(15.0)
                    }
                    painter: paint_search_desk
                }
            }
            row {
                bind_style: icon_btn_style_desk
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_click: on_next_scheme_desk
                canvas {
                    style: {
                        width: Length::Px(15.0)
                        height: Length::Px(15.0)
                    }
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
                        width: Length::Px(15.0)
                        height: Length::Px(15.0)
                    }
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
                        width: Length::Px(14.0)
                        height: Length::Px(14.0)
                    }
                    painter: paint_search_mob
                }
            }
            row {
                bind_style: icon_btn_style_mob
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_click: on_next_scheme_mob
                canvas {
                    style: {
                        width: Length::Px(14.0)
                        height: Length::Px(14.0)
                    }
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
                        width: Length::Px(14.0)
                        height: Length::Px(14.0)
                    }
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
    let home_for_sync: String = home_route_path;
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
            if vp.get_width() >= 960.0 {
                let _: bool = catalog_open.set_if_changed(false);
            }
        })
    });
    let drawer_state: DocsViewerState = state.clone();
    let build_drawer_nav = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let q: String = search_query.get();
        let (_, groups): (usize, Vec<EuvDocSectionGroup>) =
            drawer_state.filtered_section_groups(&q);
        if groups.is_empty() {
            vec![view! {
                EuvEmpty {
                    title: EMPTY_SEARCH_TITLE.to_string()
                    description: EMPTY_SEARCH_DESC.to_string()
                    tokens: live_tok
                }
            }]
        } else {
            vec![view! {
                EuvDocSectionNav {
                    groups: groups
                    active_route: active_route
                    tokens: live_tok
                }
            }]
        }
    };
    let catalog_drawer_body: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                gap: SPACE_SM
            }
            EuvInput {
                value: search_query
                placeholder: SEARCH_PLACEHOLDER.to_string()
                tokens: tokens
            }
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                bind_children: build_drawer_nav
            }
        }
    };
    let catalog_title: String = bottom_items
        .get(1)
        .map(|it: &EuvNavItem| it.get_label().clone())
        .unwrap_or_else(|| DOCS_BNAV_CATALOG_EN.to_string());
    let catalog_drawer: NodeId = view! {
        EuvDrawer {
            open: catalog_open
            title: catalog_title
            body: catalog_drawer_body
            tokens: tokens
        }
    };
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
    let mut shell: EuvAppShell = EuvAppShell::new(
        state.get_site().get_title().clone(),
        sidebar_node,
        outlet_node,
        tokens,
    )
    .route(active_route)
    .top_bar_actions(top_actions)
    .mobile_header_actions(mobile_actions)
    .breadcrumb(breadcrumb_sig)
    .swipe_routes(swipe_routes)
    .theme(state.get_theme().clone())
    .page_padding(page_pad_sig);
    if let Some(bnav) = bottom_nav_opt {
        shell = shell.bottom_nav(bnav);
    }
    let shell_node: NodeId = shell.mount();
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(shell_node, bnav_scope);
        },
        (),
    );
    view! {
        column {
            style: {
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
            }
            { shell_node }
            { cmd_modal }
            { catalog_drawer }
        }
    }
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
    if let Some(found) = site.find_by_route(&candidate) {
        return Some(found.get_route().clone());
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
            if let Some(found) = site.find_by_route(&stripped) {
                return Some(found.get_route().clone());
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
    if app.is_immersive_fullscreen() || is_fullscreen_active() {
        app.set_immersive_fullscreen(false);
        while is_fullscreen_active() {
            exit_fullscreen();
        }
    }
    let _: bool = state
        .get_active_route()
        .set_if_changed(target_route.clone());
    let _: bool = state
        .get_active_toc_slug()
        .set_if_changed(anchor.unwrap_or_default());
    target_route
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
                            && (app.is_immersive_fullscreen() || is_fullscreen_active())
                        {
                            let _: usize = EuvOverlayStack::dismiss_all();
                            app.set_immersive_fullscreen(false);
                            while is_fullscreen_active() {
                                exit_fullscreen();
                            }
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
        let _: bool = state.get_active_toc_slug().set_if_changed(anchor);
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
    let hash: u64 = app
        .step_frame()
        .map(|stats: FrameStats| stats.get_frame_hash())
        .unwrap_or(0);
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
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(code, Modifiers::default(), false),
        ));
        if key.chars().count() == 1 {
            app.dispatch_window_event(WindowEvent::TextInput(wid, key.to_string()));
        }
        app.step_frame()
            .map(|stats: FrameStats| stats.get_frame_hash())
            .unwrap_or(0)
    })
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
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        if dt_secs <= 0.0 || app.has_active_animations() || take_frame_needed() {
            return app
                .step_game_frame(dt_secs.max(0.0))
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(0);
        }
        app.get_renderer().get_last_stats().get_frame_hash()
    })
}

/// Resizes the WebAssembly documentation viewer canvas and logical viewport immediately, synchronizing real browser safe-area insets.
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
    let measured_safe: SafeAreaInsets = web_query_safe_area_insets();
    WEB_DOCS_RUNTIME.with(|slot: &RefCell<Option<(App, DocsViewerState)>>| {
        let mut borrow: RefMut<'_, Option<(App, DocsViewerState)>> = match slot.try_borrow_mut() {
            Ok(guard) => guard,
            Err(_) => return 0,
        };
        let Some((app, _)) = borrow.as_mut() else {
            return 0;
        };
        let w: u32 = width.max(320);
        let h: u32 = height.max(320);
        let scale: f32 = if dpr.is_finite() && dpr > 0.0 {
            dpr.clamp(0.5, 4.5)
        } else {
            1.0
        };
        let phys_w: u32 = ((w as f64) * (scale as f64)).round().max(1.0) as u32;
        let phys_h: u32 = ((h as f64) * (scale as f64)).round().max(1.0) as u32;
        if let Some(win) = window()
            && let Some(doc) = win.document()
            && let Ok(Some(el)) = doc.query_selector(WEB_SELECTOR_CANVAS)
            && let Ok(canvas) = el.dyn_into::<HtmlCanvasElement>()
        {
            if canvas.width() != phys_w {
                canvas.set_width(phys_w);
            }
            if canvas.height() != phys_h {
                canvas.set_height(phys_h);
            }
        }
        app.set_exact_physical_viewport(phys_w, phys_h, scale);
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
        let final_hash: u64 = if take_frame_needed() || app.has_active_animations() {
            app.step_frame()
                .map(|stats: FrameStats| stats.get_frame_hash())
                .unwrap_or(first_hash)
        } else {
            first_hash
        };
        notify_frame_needed();
        final_hash
    })
}
