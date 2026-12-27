use super::*;

/// Sanitizes a single safe-area inset scalar, clamping NaN, infinite, or negative values to `0.0`.
///
/// # Arguments
///
/// - `f32` - Candidate inset value in logical pixels.
///
/// # Returns
///
/// - `f32` - Non-negative finite inset value.
#[must_use]
fn sanitize_inset_dp(value: f32) -> f32 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// Selects the highest-refresh `DisplayModeInfo` matching `current`'s physical resolution without imposing a 60Hz cap.
///
/// # Arguments
///
/// - `DisplayModeInfo` - Currently active hardware display mode.
/// - `&[DisplayModeInfo]` - All display modes reported by the OS (`Display.getSupportedModes()`).
///
/// # Returns
///
/// - `DisplayModeInfo` - Preferred mode carrying the highest refresh rate at the native resolution.
#[must_use]
pub(crate) fn select_highest_refresh_mode(
    current: DisplayModeInfo,
    supported: &[DisplayModeInfo],
) -> DisplayModeInfo {
    let mut best: DisplayModeInfo = current;
    let target_w: u32 = current.get_physical_width();
    let target_h: u32 = current.get_physical_height();
    let mut best_hz: f32 = sanitize_inset_dp(best.get_refresh_rate_hz());
    for mode in supported.iter().copied() {
        let same_size: bool =
            mode.get_physical_width() == target_w && mode.get_physical_height() == target_h;
        let hz: f32 = sanitize_inset_dp(mode.get_refresh_rate_hz());
        if same_size && hz > best_hz {
            best = mode;
            best_hz = hz;
        }
    }
    if best_hz < MIN_REFRESH_RATE_HZ {
        for mode in supported.iter().copied() {
            let hz: f32 = sanitize_inset_dp(mode.get_refresh_rate_hz());
            if hz > best_hz {
                best = mode;
                best_hz = hz;
            }
        }
    }
    best
}

/// Computes high-refresh VSync pacing intervals (`60`/`90`/`120`/`144`/`240` Hz+) with zero 60Hz throttling.
///
/// # Arguments
///
/// - `f32` - Detected hardware display refresh rate in Hertz.
///
/// # Returns
///
/// - `FramePacingConfig` - Normalized adaptive refresh range and frame duration math.
#[must_use]
pub(crate) fn compute_frame_pacing(refresh_rate_hz: f32) -> FramePacingConfig {
    let preferred_hz: f32 = if refresh_rate_hz.is_finite() && refresh_rate_hz >= MIN_REFRESH_RATE_HZ
    {
        refresh_rate_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ)
    } else {
        FALLBACK_REFRESH_RATE_HZ
    };
    let min_hz: f32 = if preferred_hz >= 120.0 {
        PRO_MOTION_MIN_ACTIVE_HZ
    } else {
        preferred_hz.min(FALLBACK_REFRESH_RATE_HZ)
    };
    let frame_interval_secs: f32 = 1.0 / preferred_hz;
    let frame_interval_nanos: u64 = (1_000_000_000.0 / f64::from(preferred_hz)).round() as u64;
    FramePacingConfig::new(
        min_hz,
        preferred_hz,
        preferred_hz,
        frame_interval_secs,
        frame_interval_nanos,
    )
}

/// Resolves safe-area insets in logical dp, guaranteeing cold-start and Atomic Island / Dynamic Island clearance when not fullscreen.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Live visible window insets reported by the OS.
/// - `SafeAreaInsets` - Visibility-ignoring system bar and cutout insets (`getInsetsIgnoringVisibility`).
/// - `f32` - Maximum top cutout / island bounding-rect bottom edge in logical dp.
/// - `f32` - Cold-start fallback status-bar height in logical dp (`status_bar_height` dimen or `statusBarFrame`).
/// - `bool` - Whether true edge-to-edge immersive fullscreen mode is currently active.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized safe-area insets (`0` on all edges in fullscreen; cleared top/cutout otherwise).
#[must_use]
pub(crate) fn resolve_mobile_safe_area(
    visible: SafeAreaInsets,
    ignoring_visibility: SafeAreaInsets,
    cutout_bounding_top_dp: f32,
    fallback_status_bar_dp: f32,
    immersive_fullscreen: bool,
) -> SafeAreaInsets {
    if immersive_fullscreen {
        return SafeAreaInsets::default();
    }
    let top: f32 = sanitize_inset_dp(visible.get_top())
        .max(sanitize_inset_dp(ignoring_visibility.get_top()))
        .max(sanitize_inset_dp(cutout_bounding_top_dp))
        .max(sanitize_inset_dp(fallback_status_bar_dp));
    let right: f32 = sanitize_inset_dp(visible.get_right())
        .max(sanitize_inset_dp(ignoring_visibility.get_right()));
    let bottom: f32 = sanitize_inset_dp(visible.get_bottom())
        .max(sanitize_inset_dp(ignoring_visibility.get_bottom()));
    let left: f32 = sanitize_inset_dp(visible.get_left())
        .max(sanitize_inset_dp(ignoring_visibility.get_left()));
    SafeAreaInsets::new(top, right, bottom, left)
}

/// Converts a non-negative physical pixel count to logical dp using display density `scale`.
///
/// # Arguments
///
/// - `i32` - Physical pixel measurement.
/// - `f32` - Sanitized display density scale (`>= 0.75`).
///
/// # Returns
///
/// - `f32` - Logical dp value.
#[must_use]
fn px_to_dp(px: i32, scale: f32) -> f32 {
    (px.max(0) as f32) / scale
}

/// Converts raw Android physical-pixel window insets, cutout rects, and status-bar fallback into logical `SafeAreaInsets`.
///
/// # Arguments
///
/// - `[i32; 4]` - Visible insets `[top, right, bottom, left]` in physical pixels.
/// - `[i32; 4]` - Ignoring-visibility insets `[top, right, bottom, left]` in physical pixels.
/// - `i32` - Maximum top display-cutout / Atomic Island bounding-rect bottom edge in physical pixels.
/// - `i32` - Fallback Android `status_bar_height` system dimen in physical pixels.
/// - `f32` - Active display density scale (`displayMetrics.density`).
/// - `bool` - Whether immersive fullscreen mode is active.
///
/// # Returns
///
/// - `SafeAreaInsets` - Resolved logical-dp safe-area insets.
#[must_use]
pub(crate) fn resolve_safe_area_from_px(
    visible_px: [i32; 4],
    ignoring_visibility_px: [i32; 4],
    cutout_max_bottom_px: i32,
    fallback_status_bar_px: i32,
    density: f32,
    immersive_fullscreen: bool,
) -> SafeAreaInsets {
    let scale: f32 = if density.is_finite() && density >= 0.75 {
        density
    } else {
        1.0
    };
    let visible: SafeAreaInsets = SafeAreaInsets::new(
        px_to_dp(visible_px[0], scale),
        px_to_dp(visible_px[1], scale),
        px_to_dp(visible_px[2], scale),
        px_to_dp(visible_px[3], scale),
    );
    let ignoring: SafeAreaInsets = SafeAreaInsets::new(
        px_to_dp(ignoring_visibility_px[0], scale),
        px_to_dp(ignoring_visibility_px[1], scale),
        px_to_dp(ignoring_visibility_px[2], scale),
        px_to_dp(ignoring_visibility_px[3], scale),
    );
    resolve_mobile_safe_area(
        visible,
        ignoring,
        px_to_dp(cutout_max_bottom_px, scale),
        px_to_dp(fallback_status_bar_px, scale),
        immersive_fullscreen,
    )
}

/// Parses a single browser CSS safe-area pixel length (e.g. `"0px"`, `"47px"`, `"59.5px"`) into logical pixels without ever fabricating a non-zero fallback.
///
/// # Arguments
///
/// - `&str` - Raw CSS computed property value string from `getComputedStyle`.
///
/// # Returns
///
/// - `f32` - Exact finite inset in logical CSS pixels (`0.0` when unset, `"0px"`, unexpanded `env(...)`, negative, or non-finite).
#[must_use]
pub(crate) fn parse_css_safe_area_px(raw: &str) -> f32 {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return 0.0;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(CSS_SAFE_AREA_FUNC_ENV)
        || lower.starts_with(CSS_SAFE_AREA_FUNC_VAR)
        || lower.starts_with(CSS_SAFE_AREA_FUNC_CALC)
    {
        return 0.0;
    }
    let numeric: &str = lower
        .strip_suffix(CSS_SAFE_AREA_PX_SUFFIX)
        .unwrap_or(lower.as_str())
        .trim();
    let parsed: f32 = numeric.parse::<f32>().unwrap_or(0.0);
    if parsed.is_finite() && parsed > 0.0 && parsed <= CSS_SAFE_AREA_MAX_DP {
        parsed
    } else {
        0.0
    }
}

/// Parses four browser CSS `env(safe-area-inset-*)` computed strings into `SafeAreaInsets`, returning strictly `0.0` for any edge without a real inset.
///
/// # Arguments
///
/// - `&str` - Computed top safe-area inset CSS string.
/// - `&str` - Computed right safe-area inset CSS string.
/// - `&str` - Computed bottom safe-area inset CSS string.
/// - `&str` - Computed left safe-area inset CSS string.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized browser safe-area insets.
#[must_use]
pub(crate) fn parse_web_safe_area_css(
    top: &str,
    right: &str,
    bottom: &str,
    left: &str,
) -> SafeAreaInsets {
    SafeAreaInsets::new(
        parse_css_safe_area_px(top),
        parse_css_safe_area_px(right),
        parse_css_safe_area_px(bottom),
        parse_css_safe_area_px(left),
    )
}

/// Sanitizes browser-reported `env(safe-area-inset-*)` values against live display mode and viewport geometry so normal mobile browser tabs whose toolbar/status bar already sits above the `<canvas>` never create a blank top gap while preserving real notch, Dynamic Island, side-cutout, and home-indicator protection.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Raw CSS safe-area insets reported by the browser.
/// - `bool` - `true` when running in PWA `standalone`/`fullscreen`/`minimal-ui` or DOM Fullscreen mode.
/// - `f32` - Effective large/layout CSS viewport height in logical pixels (`max(100lvh, clientHeight, innerHeight)`).
/// - `f32` - Orientation-aligned physical `window.screen` CSS axis height (`0.0` when unavailable).
/// - `f32` - Active `<canvas>` top offset in CSS pixels (`getBoundingClientRect().top.max(0.0)`).
///
/// # Returns
///
/// - `SafeAreaInsets` - Effective safe-area insets reflecting actual obstructions over the `<canvas>`.
#[must_use]
pub(crate) fn sanitize_web_safe_area_insets(
    raw: SafeAreaInsets,
    is_standalone_or_fullscreen: bool,
    viewport_height: f32,
    screen_axis_height: f32,
    canvas_top_offset: f32,
) -> SafeAreaInsets {
    let clamp_edge: fn(f32) -> f32 = |val: f32| -> f32 {
        if val.is_finite() && val > 0.0 && val <= CSS_SAFE_AREA_MAX_DP {
            val
        } else {
            0.0
        }
    };
    let raw_top: f32 = clamp_edge(raw.get_top());
    let right: f32 = clamp_edge(raw.get_right());
    let bottom: f32 = clamp_edge(raw.get_bottom());
    let left: f32 = clamp_edge(raw.get_left());
    let top_offset: f32 = if canvas_top_offset.is_finite() && canvas_top_offset > 0.5 {
        canvas_top_offset
    } else {
        0.0
    };
    let eff_top: f32 = if raw_top <= 0.5 {
        0.0
    } else if top_offset > 0.0 {
        (raw_top - top_offset).max(0.0)
    } else if is_standalone_or_fullscreen {
        raw_top
    } else if screen_axis_height.is_finite()
        && screen_axis_height > 0.0
        && viewport_height.is_finite()
        && viewport_height > 0.0
    {
        let outside_chrome_h: f32 = (screen_axis_height - viewport_height).max(0.0);
        if outside_chrome_h >= raw_top - 1.0 {
            0.0
        } else {
            (raw_top - outside_chrome_h).max(0.0)
        }
    } else {
        raw_top
    };
    SafeAreaInsets::new(eff_top, right, bottom, left)
}

/// Classifies a Web browser host into `Phone`, `Tablet`, or desktop `Browser` from User-Agent, touch capabilities, coarse-pointer media query, and viewport short side.
///
/// # Arguments
///
/// - `&str` - Browser `navigator.userAgent` string.
/// - `u32` - Browser `navigator.maxTouchPoints` count.
/// - `bool` - Whether `matchMedia("(pointer: coarse)")` matches.
/// - `f32` - Shorter CSS viewport dimension (`min(innerWidth, innerHeight)`, or `0.0` when unavailable).
///
/// # Returns
///
/// - `DeviceFormFactor` - Detected Web host form factor (`Phone`, `Tablet`, or `Browser`).
#[must_use]
pub(crate) fn classify_web_form_factor(
    user_agent: &str,
    max_touch_points: u32,
    coarse_pointer: bool,
    viewport_short_side_css: f32,
) -> DeviceFormFactor {
    let ua: String = user_agent.to_ascii_lowercase();
    let short_side: f32 = if viewport_short_side_css.is_finite() && viewport_short_side_css > 0.0 {
        viewport_short_side_css
    } else {
        0.0
    };
    if ua.contains(WEB_UA_IPHONE) || ua.contains(WEB_UA_IPOD) {
        return DeviceFormFactor::Phone;
    }
    if ua.contains(WEB_UA_IPAD) || ua.contains(WEB_UA_TABLET) || ua.contains(WEB_UA_SILK) {
        return DeviceFormFactor::Tablet;
    }
    if ua.contains(WEB_UA_MACINTOSH) && max_touch_points >= 2 {
        return DeviceFormFactor::Tablet;
    }
    if ua.contains(WEB_UA_ANDROID) || ua.contains(WEB_UA_HARMONY) || ua.contains(WEB_UA_OPENHARMONY)
    {
        if ua.contains(WEB_UA_MOBILE)
            || (short_side > 0.0 && short_side < WEB_PHONE_SHORT_SIDE_MAX_CSS)
        {
            return DeviceFormFactor::Phone;
        }
        return DeviceFormFactor::Tablet;
    }
    if ua.contains(WEB_UA_MOBILE) {
        return DeviceFormFactor::Phone;
    }
    if coarse_pointer && max_touch_points > 0 {
        if short_side > 0.0 && short_side < WEB_PHONE_SHORT_SIDE_MAX_CSS {
            return DeviceFormFactor::Phone;
        }
        if short_side == 0.0 || short_side <= WEB_TABLET_SHORT_SIDE_MAX_CSS {
            return DeviceFormFactor::Tablet;
        }
    }
    DeviceFormFactor::Browser
}

/// Encodes a Web `DeviceFormFactor` into its compact atomic cache tag.
///
/// # Arguments
///
/// - `DeviceFormFactor` - Form factor to encode.
///
/// # Returns
///
/// - `u8` - Non-zero encoded tag (`1` = Browser, `2` = Phone, `3` = Tablet).
#[must_use]
fn encode_web_form_factor_tag(factor: DeviceFormFactor) -> u8 {
    match factor {
        DeviceFormFactor::Phone => WEB_FORM_FACTOR_PHONE,
        DeviceFormFactor::Tablet => WEB_FORM_FACTOR_TABLET,
        _ => WEB_FORM_FACTOR_BROWSER,
    }
}

/// Decodes an atomic Web form-factor tag back into `Option<DeviceFormFactor>`.
///
/// # Arguments
///
/// - `u8` - Stored atomic tag.
///
/// # Returns
///
/// - `Option<DeviceFormFactor>` - Decoded form factor when non-zero.
#[must_use]
fn decode_web_form_factor_tag(tag: u8) -> Option<DeviceFormFactor> {
    match tag {
        WEB_FORM_FACTOR_BROWSER => Some(DeviceFormFactor::Browser),
        WEB_FORM_FACTOR_PHONE => Some(DeviceFormFactor::Phone),
        WEB_FORM_FACTOR_TABLET => Some(DeviceFormFactor::Tablet),
        _ => None,
    }
}

/// Queries live browser `navigator` and `matchMedia` properties on `wasm32` to classify the Web host form factor.
///
/// # Returns
///
/// - `DeviceFormFactor` - Live detected form factor on browser targets (`Browser` on non-browser hosts).
#[must_use]
fn probe_web_form_factor_live() -> DeviceFormFactor {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        let Some(win) = window() else {
            return DeviceFormFactor::Browser;
        };
        let nav: Navigator = win.navigator();
        let ua: String = nav.user_agent().unwrap_or_default();
        let max_touch_points: u32 =
            Reflect::get(nav.as_ref(), &JsValue::from_str(WEB_PROP_MAX_TOUCH_POINTS))
                .ok()
                .and_then(|val: JsValue| val.as_f64())
                .filter(|v: &f64| v.is_finite() && *v >= 0.0)
                .map_or(0, |v: f64| v.round() as u32);
        let coarse_pointer: bool = win
            .match_media(WEB_MEDIA_COARSE_POINTER)
            .ok()
            .flatten()
            .is_some_and(|mql: MediaQueryList| mql.matches());
        let iw: f32 = win
            .inner_width()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|v: &f64| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0) as f32;
        let ih: f32 = win
            .inner_height()
            .ok()
            .and_then(|val: JsValue| val.as_f64())
            .filter(|v: &f64| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0) as f32;
        let short_side: f32 = if iw > 0.0 && ih > 0.0 {
            iw.min(ih)
        } else {
            iw.max(ih)
        };
        classify_web_form_factor(&ua, max_touch_points, coarse_pointer, short_side)
    }
    #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
    {
        DeviceFormFactor::Browser
    }
}

/// Returns the active Web host form factor (`Phone`, `Tablet`, or `Browser`), honoring explicit overrides and caching live browser probes.
///
/// # Returns
///
/// - `DeviceFormFactor` - Resolved Web host form factor.
#[must_use]
pub(crate) fn detect_web_form_factor() -> DeviceFormFactor {
    if let Some(overridden) =
        decode_web_form_factor_tag(WEB_FORM_FACTOR_OVERRIDE.load(Ordering::Acquire))
    {
        return overridden;
    }
    if let Some(cached) = decode_web_form_factor_tag(WEB_FORM_FACTOR_CACHE.load(Ordering::Acquire))
    {
        return cached;
    }
    let probed: DeviceFormFactor = probe_web_form_factor_live();
    WEB_FORM_FACTOR_CACHE.store(encode_web_form_factor_tag(probed), Ordering::Release);
    probed
}

/// Invalidates and re-probes the cached browser device form factor (e.g. after viewport resize or orientation change).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn refresh_web_form_factor_cache() {
    WEB_FORM_FACTOR_CACHE.store(WEB_FORM_FACTOR_UNPROBED, Ordering::Release);
    let _: DeviceFormFactor = detect_web_form_factor();
}

/// Sets or clears an explicit Web host `DeviceFormFactor` override for deterministic testing or host-injected form factors.
///
/// # Arguments
///
/// - `Option<DeviceFormFactor>` - `Some(factor)` to override `PlatformKind::Web` form-factor detection; `None` to restore automatic browser probing.
pub(crate) fn set_web_form_factor_override(factor: Option<DeviceFormFactor>) {
    let tag: u8 = factor.map_or(WEB_FORM_FACTOR_UNPROBED, encode_web_form_factor_tag);
    WEB_FORM_FACTOR_OVERRIDE.store(tag, Ordering::Release);
    WEB_FORM_FACTOR_CACHE.store(WEB_FORM_FACTOR_UNPROBED, Ordering::Release);
}
