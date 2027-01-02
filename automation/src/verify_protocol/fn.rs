use super::*;

/// Returns `true` when `VerifyCountingAllocator` is actively installed as the process `#[global_allocator]`.
///
/// # Returns
///
/// - `bool` - `true` iff at least one allocation has passed through `VerifyCountingAllocator`.
#[must_use]
pub(crate) fn is_verify_allocator_installed() -> bool {
    let probe: Box<u8> = Box::new(1);
    drop(probe);
    VERIFY_ALLOCATOR_INSTALLED.load(Ordering::Acquire)
}

/// Returns the canonical `<os>-<arch>` host platform tag stamped onto protocol reports.
///
/// # Returns
///
/// - `String` - Normalized platform tag (e.g. `"macos-aarch64"`, `"linux-x86_64"`, `"wasm32-unknown"`).
#[must_use]
pub(crate) fn host_platform_tag() -> String {
    format!("{OS}-{ARCH}")
}

/// Computes an elapsed millisecond count since `started` across native, browser WebAssembly, and `guest-wasm`.
///
/// # Arguments
///
/// - `MonotonicInstant` - Start instant captured at probe entry.
///
/// # Returns
///
/// - `u64` - Elapsed milliseconds.
#[must_use]
fn elapsed_ms_since(started: MonotonicInstant) -> u64 {
    started.elapsed().as_millis() as u64
}

/// Computes sorted percentile `pct` (`0.0..=1.0`) from a slice of positive millisecond samples.
///
/// # Arguments
///
/// - `&mut [f64]` - Sample buffer sorted in-place.
/// - `f64` - Quantile in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f64` - Quantile value in milliseconds.
#[must_use]
fn percentile_ms(samples: &mut [f64], pct: f64) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    samples.sort_by(|left: &f64, right: &f64| left.total_cmp(right));
    let max_idx: usize = samples.len().saturating_sub(1);
    let idx: usize = ((max_idx as f64) * pct.clamp(0.0, 1.0)).ceil() as usize;
    samples[idx.min(max_idx)]
}

/// Computes normalized Sobel edge-sharpness score on an RGBA8 framebuffer (`mean_gradient_mag`).
///
/// # Arguments
///
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
///
/// # Returns
///
/// - `f64` - Non-negative Sobel gradient sharpness metric (`0.0` for uniform/empty buffers).
#[must_use]
pub(crate) fn compute_framebuffer_sharpness(fb: &Framebuffer) -> f64 {
    let width: usize = fb.get_width() as usize;
    let height: usize = fb.get_height() as usize;
    let pixels: &[u8] = fb.get_pixels().as_slice();
    if width < 3 || (height < 3) {
        return 0.0;
    }
    if pixels.len() < width * height * 4 {
        return 0.0;
    }
    let mut luma: Vec<f64> = Vec::with_capacity(width * height);
    for px in pixels.as_chunks::<4>().0 {
        let l_val: f64 =
            0.2126 * (px[0] as f64) + 0.7152 * (px[1] as f64) + 0.0722 * (px[2] as f64);
        luma.push(l_val);
    }
    let mut edge_sum: f64 = 0.0;
    let mut edge_count: usize = 0;
    for row in 1..(height - 1) {
        for col in 1..(width - 1) {
            let tl: f64 = luma[(row - 1) * width + (col - 1)];
            let tc: f64 = luma[(row - 1) * width + col];
            let tr: f64 = luma[(row - 1) * width + (col + 1)];
            let ml: f64 = luma[row * width + (col - 1)];
            let mr: f64 = luma[row * width + (col + 1)];
            let bl: f64 = luma[(row + 1) * width + (col - 1)];
            let bc: f64 = luma[(row + 1) * width + col];
            let br: f64 = luma[(row + 1) * width + (col + 1)];
            let gx: f64 = -tl + tr - 2.0 * ml + 2.0 * mr - bl + br;
            let gy: f64 = -tl - 2.0 * tc - tr + bl + 2.0 * bc + br;
            let mag: f64 = (gx * gx + gy * gy).sqrt();
            if mag >= 8.0 {
                edge_sum += mag;
                edge_count += 1;
            }
        }
    }
    if edge_count == 0 {
        0.0
    } else {
        edge_sum / (edge_count as f64)
    }
}

/// Computes global luminance SSIM (`[0.0, 1.0]`) and RGB PSNR (dB, capped at `100.0`) between two equal-sized RGBA8 buffers.
///
/// # Arguments
///
/// - `&[u8]` - Candidate RGBA8 pixel bytes.
/// - `&[u8]` - Reference RGBA8 pixel bytes.
///
/// # Returns
///
/// - `(f64, f64)` - Tuple `(ssim, psnr_db)`.
#[must_use]
pub(crate) fn compute_rgba_ssim_psnr(candidate: &[u8], reference: &[u8]) -> (f64, f64) {
    let px_count: usize = candidate.len().min(reference.len()) / 4;
    if px_count == 0 {
        return (0.0, 0.0);
    }
    let mut sum_x: f64 = 0.0;
    let mut sum_y: f64 = 0.0;
    let mut sq_err_sum: f64 = 0.0;
    let mut luma_x: Vec<f64> = Vec::with_capacity(px_count);
    let mut luma_y: Vec<f64> = Vec::with_capacity(px_count);
    for idx in 0..px_count {
        let base: usize = idx * 4;
        let xr: f64 = candidate[base] as f64;
        let xg: f64 = candidate[base + 1] as f64;
        let xb: f64 = candidate[base + 2] as f64;
        let yr: f64 = reference[base] as f64;
        let yg: f64 = reference[base + 1] as f64;
        let yb: f64 = reference[base + 2] as f64;
        let dr: f64 = xr - yr;
        let dg: f64 = xg - yg;
        let db: f64 = xb - yb;
        sq_err_sum += dr * dr + dg * dg + db * db;
        let lx: f64 = 0.2126 * xr + 0.7152 * xg + 0.0722 * xb;
        let ly: f64 = 0.2126 * yr + 0.7152 * yg + 0.0722 * yb;
        sum_x += lx;
        sum_y += ly;
        luma_x.push(lx);
        luma_y.push(ly);
    }
    let n_f: f64 = px_count as f64;
    let mean_x: f64 = sum_x / n_f;
    let mean_y: f64 = sum_y / n_f;
    let mut var_x: f64 = 0.0;
    let mut var_y: f64 = 0.0;
    let mut cov_xy: f64 = 0.0;
    for idx in 0..px_count {
        let dx: f64 = luma_x[idx] - mean_x;
        let dy: f64 = luma_y[idx] - mean_y;
        var_x += dx * dx;
        var_y += dy * dy;
        cov_xy += dx * dy;
    }
    var_x /= n_f;
    var_y /= n_f;
    cov_xy /= n_f;
    let c1: f64 = (0.01 * 255.0) * (0.01 * 255.0);
    let c2: f64 = (0.03 * 255.0) * (0.03 * 255.0);
    let num: f64 = (2.0 * mean_x * mean_y + c1) * (2.0 * cov_xy + c2);
    let den: f64 = (mean_x * mean_x + mean_y * mean_y + c1) * (var_x + var_y + c2);
    let ssim: f64 = if den > 0.0 {
        (num / den).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let mse: f64 = sq_err_sum / (n_f * 3.0);
    let psnr_db: f64 = if mse <= 1.0e-12 {
        100.0
    } else {
        (10.0 * ((255.0 * 255.0) / mse).log10()).min(100.0)
    };
    (ssim, psnr_db)
}

/// Computes the maximum per-channel RGB delta (`0.0..=255.0`) between two equal-sized RGBA8 buffers.
///
/// # Arguments
///
/// - `&[u8]` - First RGBA8 pixel slice.
/// - `&[u8]` - Second RGBA8 pixel slice.
///
/// # Returns
///
/// - `f64` - Maximum channel absolute difference across RGB channels.
#[must_use]
fn compute_max_rgb_drift(before: &[u8], after: &[u8]) -> f64 {
    let px_count: usize = before.len().min(after.len()) / 4;
    let mut max_diff: u8 = 0;
    for idx in 0..px_count {
        let base: usize = idx * 4;
        for ch in 0..3usize {
            let diff: u8 = before[base + ch].abs_diff(after[base + ch]);
            if diff > max_diff {
                max_diff = diff;
            }
        }
    }
    f64::from(max_diff)
}

/// Computes frame-to-frame mean luminance variance across consecutive RGBA8 image buffers.
///
/// # Arguments
///
/// - `&[Vec<u8>]` - Sequence of consecutive rendered RGBA8 buffers.
///
/// # Returns
///
/// - `f64` - Mean squared frame-to-frame pixel luminance difference (`0.0` when temporally stable).
#[must_use]
fn compute_temporal_luminance_variance(frames: &[Vec<u8>]) -> f64 {
    if frames.len() < 2 {
        return 0.0;
    }
    let mut max_pair_var: f64 = 0.0;
    for pair in frames.windows(2) {
        let prev: &[u8] = pair[0].as_slice();
        let next: &[u8] = pair[1].as_slice();
        let px_count: usize = prev.len().min(next.len()) / 4;
        if px_count == 0 {
            continue;
        }
        let mut sq_sum: f64 = 0.0;
        for idx in 0..px_count {
            let base: usize = idx * 4;
            let l0: f64 = 0.2126 * (prev[base] as f64)
                + 0.7152 * (prev[base + 1] as f64)
                + 0.0722 * (prev[base + 2] as f64);
            let l1: f64 = 0.2126 * (next[base] as f64)
                + 0.7152 * (next[base + 1] as f64)
                + 0.0722 * (next[base + 2] as f64);
            let diff: f64 = l1 - l0;
            sq_sum += diff * diff;
        }
        let pair_var: f64 = sq_sum / (px_count as f64);
        if pair_var > max_pair_var {
            max_pair_var = pair_var;
        }
    }
    max_pair_var
}

/// Evaluates all 34 `(DesignScheme, ThemeMode)` palettes for WCAG AA contrast and hover-invariant fg/border rules.
///
/// # Returns
///
/// - `(u64, f64, u64)` - Tuple `(theme_pairs_checked, min_wcag_contrast_ratio, hover_invariance_violations)`.
#[must_use]
fn audit_all_thirty_four_themes() -> (u64, f64, u64) {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let surface_roles: [SurfaceRole; 9] = [
        SurfaceRole::Background,
        SurfaceRole::Card,
        SurfaceRole::Primary,
        SurfaceRole::Secondary,
        SurfaceRole::Muted,
        SurfaceRole::Accent,
        SurfaceRole::Destructive,
        SurfaceRole::Success,
        SurfaceRole::Warning,
    ];
    let interaction_roles: [InteractionRole; 9] = [
        InteractionRole::SolidPrimary,
        InteractionRole::SolidDestructive,
        InteractionRole::SecondarySurface,
        InteractionRole::OutlineSurface,
        InteractionRole::GhostSurface,
        InteractionRole::LinkSurface,
        InteractionRole::SegmentedPill,
        InteractionRole::NavItem,
        InteractionRole::OptionItem,
    ];
    let mut pairs_checked: u64 = 0;
    let mut min_contrast: f64 = 21.0;
    let mut hover_violations: u64 = 0;
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            pairs_checked += 1;
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            for srole in surface_roles.into_iter() {
                let surface: SurfaceColors = palette.surface(srole);
                let effective_bg: Color =
                    ThemeTokens::blend_over(surface.get_bg(), palette.get_background());
                let ratio: f64 =
                    f64::from(ThemeTokens::contrast_ratio(surface.get_fg(), effective_bg));
                if ratio < min_contrast {
                    min_contrast = ratio;
                }
            }
            for irole in interaction_roles.into_iter() {
                let parent_bg: Color = match irole {
                    InteractionRole::SegmentedPill => palette.get_muted(),
                    InteractionRole::NavItem | InteractionRole::OptionItem => palette.get_card(),
                    InteractionRole::SolidPrimary
                    | InteractionRole::SolidDestructive
                    | InteractionRole::SecondarySurface
                    | InteractionRole::OutlineSurface
                    | InteractionRole::GhostSurface
                    | InteractionRole::LinkSurface
                    | InteractionRole::Custom(_) => palette.get_background(),
                };
                for active in [false, true] {
                    let idle: SurfaceColors =
                        palette.interaction_colors(irole, active, false, false);
                    let hovered: SurfaceColors =
                        palette.interaction_colors(irole, active, true, false);
                    let pressed: SurfaceColors =
                        palette.interaction_colors(irole, active, true, true);
                    if hovered.get_fg() != idle.get_fg()
                        || hovered.get_border() != idle.get_border()
                        || pressed.get_fg() != idle.get_fg()
                        || pressed.get_border() != idle.get_border()
                    {
                        hover_violations += 1;
                    }
                    for state in [idle, hovered, pressed] {
                        let effective_bg: Color =
                            ThemeTokens::blend_over(state.get_bg(), parent_bg);
                        let ratio: f64 =
                            f64::from(ThemeTokens::contrast_ratio(state.get_fg(), effective_bg));
                        if ratio < min_contrast {
                            min_contrast = ratio;
                        }
                    }
                }
            }
        }
    }
    (pairs_checked, min_contrast, hover_violations)
}

/// Constructs a headless software `App` with explicit viewport dimensions and scale factor.
///
/// # Arguments
///
/// - `PlatformKind` - Emulated platform kind.
/// - `u32` - Logical width in pixels.
/// - `u32` - Logical height in pixels.
/// - `f32` - Physical scale factor.
/// - `SafeAreaInsets` - Simulated device safe-area insets.
///
/// # Returns
///
/// - `Result<App, PlatformError>` - Configured headless `App`.
fn create_probe_app(
    kind: PlatformKind,
    width: u32,
    height: u32,
    scale: f32,
    safe_area: SafeAreaInsets,
) -> Result<App, PlatformError> {
    let mut backend: HeadlessPlatform = HeadlessPlatform::emulating(kind, scale, safe_area);
    let _: &mut HeadlessPlatform = backend.set_refresh_rate_hz(60.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    App::with_platform(cfg, Box::new(backend))
}

/// Counts interactive fullscreen buttons mounted inside `app`'s scene tree for single-button contract checks.
///
/// # Arguments
///
/// - `&App` - Rendered application runtime.
///
/// # Returns
///
/// - `usize` - Number of visible nodes matching fullscreen button accessibility labels or keys.
#[must_use]
fn count_fullscreen_buttons(app: &App) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: usize = 0;
            for node in tree.get_nodes().iter() {
                if node.style_ref().get_layout().get_display() == Display::None {
                    continue;
                }
                let is_fs_a11y: bool = node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button
                        && props.get_label() == VERIFY_PROBE_BTN_LABEL
                });
                if is_fs_a11y {
                    found += 1;
                }
            }
            found
        },
        0,
    )
}

/// Runs Suite 1 (`ui_consistency`): real `UiAnomalyAuditor` across Desktop/Mobile Light/Dark, BackdropBlur Z-order, 34-theme contrast, and fullscreen button parity.
///
/// # Arguments
///
/// - `bool` - Whether to sweep all 7 canonical responsive viewports under strict zero-warning auditing.
/// - `&mut Vec<VerifyFailure>` - Shared failure accumulator.
///
/// # Returns
///
/// - `(UiConsistencySuiteReport, f64)` - Populated UI suite report paired with the measured 34-theme WCAG contrast floor.
fn probe_ui_consistency_suite(
    multi_viewport: bool,
    failures: &mut Vec<VerifyFailure>,
) -> (UiConsistencySuiteReport, f64) {
    let started: MonotonicInstant = MonotonicInstant::now();
    let mut total_errors: u64 = 0;
    let mut total_warnings: u64 = 0;
    let mut total_overlaps: u64 = 0;
    let mut total_clipping: u64 = 0;
    let mut total_blur_violations: u64 = 0;
    let mut fullscreen_btn_violations: u64 = 0;
    let mut total_orphan_buttons: u64 = 0;
    let mut total_interior_voids: u64 = 0;
    let audit_cfg: UiAnomalyAuditConfig = if multi_viewport {
        UiAnomalyAuditConfig::strict()
    } else {
        {
            let mut item_val: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
            let _: &mut UiAnomalyAuditConfig = item_val.set_check_orphan_input_action_button(true);
            let _: &mut UiAnomalyAuditConfig = item_val.set_check_interior_blank_void(true);
            item_val
        }
    };
    let full_matrix: [(PlatformKind, u32, u32, ThemeMode); 7] = [
        (PlatformKind::Ios, 320, 568, ThemeMode::Dark),
        (PlatformKind::Android, 360, 780, ThemeMode::Light),
        (PlatformKind::Ios, 390, 844, ThemeMode::Dark),
        (PlatformKind::Ios, 768, 1024, ThemeMode::Light),
        (PlatformKind::MacOs, 1024, 768, ThemeMode::Dark),
        (PlatformKind::MacOs, 1280, 800, ThemeMode::Light),
        (PlatformKind::MacOs, 1440, 900, ThemeMode::Dark),
    ];
    let fast_matrix: [(PlatformKind, u32, u32, ThemeMode); 2] = [
        (PlatformKind::MacOs, 1280, 800, ThemeMode::Light),
        (PlatformKind::Ios, 390, 844, ThemeMode::Dark),
    ];
    let active_slice: &[(PlatformKind, u32, u32, ThemeMode)] = if multi_viewport {
        &full_matrix
    } else {
        &fast_matrix
    };
    for &(kind, width, height, mode) in active_slice.iter() {
        reset_verify_reactive_runtime();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let safe_area: SafeAreaInsets = if kind == PlatformKind::Ios {
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0)
        } else {
            SafeAreaInsets::default()
        };
        if let Ok(mut app) = create_probe_app(kind, width, height, 2.0, safe_area) {
            let _: NodeId = app.mount(move || {
                let root_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::new(
                        safe_area.get_top() + 12.0,
                        16.0,
                        safe_area.get_bottom() + 12.0,
                        16.0,
                    ))
                    Space::Gap(Length::Number(SPACE_MD))
                    Paint::Background(palette.get_background())
                };
                let header_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(48.0))
                    Space::Padding(Edges::symmetric(6.0, 12.0))
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Layout::ZIndex(ZIndex::Layer(60))
                };
                let title_style: Style = style! {
                    Text::Size(Length::Number(15.0))
                    Text::Color(palette.get_card_foreground())
                };
                let fs_btn_style: Style = style! {
                    Width::Size(Length::Number(32.0))
                    Height::Size(Length::Number(32.0))
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::Center)
                    Paint::Background(palette.get_secondary())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Interact::Cursor(CursorIcon::Pointer)
                };
                let card_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_lg()))
                    Layout::Overflow(Overflow::Hidden)
                };
                let body_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_card_foreground())
                };
                let mut ctx: Context = Context::current();
                let fs_btn: NodeId = ctx.view(fs_btn_style);
                ctx.set_a11y(
                    fs_btn,
                    A11yProps::new(A11yRole::Button, VERIFY_PROBE_BTN_LABEL.to_string()),
                );
                let input_sig: Signal<String> = Signal::new(VERIFY_PROBE_INPUT_VAL.to_string());
                let send_btn: NodeId = EuvButton::new(VERIFY_PROBE_SEND_LABEL.to_string(), tokens)
                    .small()
                    .mount();
                let inline_input: NodeId =
                    EuvInput::new(input_sig, VERIFY_PROBE_INPUT_HINT.to_string(), tokens)
                        .trailing(send_btn)
                        .mount();
                let root_node: NodeId = view! {
                    column {
                        style: root_style
                        row {
                            style: header_style
                            text {
                                style: title_style
                                { VERIFY_PROBE_NAV_TITLE }
                            }
                            { fs_btn }
                        }
                        column {
                            style: card_style
                            text {
                                style: title_style
                                { VERIFY_PROBE_CARD_TITLE }
                            }
                            text {
                                style: body_style
                                { VERIFY_PROBE_CARD_SUB }
                            }
                            EuvBadge {
                                label: VERIFY_PROBE_BADGE_TXT.to_string()
                                tone: EuvTone::Primary
                                tokens: tokens
                            }
                            EuvProgress {
                                value: 0.72
                                tokens: tokens
                            }
                            EuvButton {
                                label: VERIFY_PROBE_BUTTON_TXT.to_string()
                                tokens: tokens
                            }
                            { inline_input }
                        }
                    }
                };
                root_node
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            total_errors += report.get_error_count() as u64;
            total_warnings += report.get_warning_count() as u64;
            for finding in report.get_findings().iter() {
                if finding.get_severity() == UiAnomalySeverity::Error {
                    match finding.get_rule() {
                        UiAnomalyRule::SiblingOverlap
                        | UiAnomalyRule::DisplayListZOrder
                        | UiAnomalyRule::PaintedTextOverlap
                        | UiAnomalyRule::TextNativeBoxOverflow => {
                            total_overlaps += 1;
                        }
                        UiAnomalyRule::ClippedOrOverflowingContent
                        | UiAnomalyRule::EdgeFlushInset
                        | UiAnomalyRule::ViewportHorizontalOverflow => {
                            total_clipping += 1;
                        }
                        UiAnomalyRule::OrphanInputActionButton => {
                            total_orphan_buttons += 1;
                        }
                        UiAnomalyRule::InteriorBlankVoid => {
                            total_interior_voids += 1;
                        }
                        UiAnomalyRule::SafeAreaCollision
                        | UiAnomalyRule::ContrastFloor
                        | UiAnomalyRule::SiblingControlHeightParity
                        | UiAnomalyRule::ScrollTrapWithoutChaining
                        | UiAnomalyRule::ReactiveRenderCoherency
                        | UiAnomalyRule::DualScrollRegion
                        | UiAnomalyRule::RowControlAlignmentDrift
                        | UiAnomalyRule::IdleLayoutJitter
                        | UiAnomalyRule::ExcessiveBlankVoid
                        | UiAnomalyRule::StaleGhostPixels
                        | UiAnomalyRule::FullscreenStateParity
                        | UiAnomalyRule::ExcessiveBackdropBlur
                        | UiAnomalyRule::OccludedInteractiveControl
                        | UiAnomalyRule::ContinuousDirtyFrames
                        | UiAnomalyRule::ScrollbarAlignmentDrift => {}
                    }
                }
            }
            let fs_count: usize = count_fullscreen_buttons(&app);
            if fs_count != 1 {
                fullscreen_btn_violations += 1;
            }
        } else {
            total_errors += 1;
        }
    }
    let mut blur_tree: SceneTree = SceneTree::default();
    let blur_root: NodeId = blur_tree.get_root();
    let mut blur_root_style: Style = Style::default();
    let _: &mut LayoutStyle = blur_root_style
        .get_mut_layout()
        .set_width(Length::Number(360.0))
        .set_height(Length::Number(240.0));
    blur_tree.set_style(blur_root, blur_root_style);
    let mut nav_bar_style: Style = Style::default();
    let _: &mut LayoutStyle = nav_bar_style
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_top(Some(0.0))
        .set_left(Some(0.0))
        .set_width(Length::Number(360.0))
        .set_height(Length::Number(52.0))
        .set_z_index(60);
    let nav_id: NodeId = blur_tree.create_node(NodeKind::View, nav_bar_style);
    blur_tree.append_child(blur_root, nav_id);
    let mut blur_layout: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = blur_layout.compute(&mut blur_tree, Size::new(360.0, 240.0));
    let mut blur_text_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = blur_text_style.set_color(COLOR_WHITE);
    let mut blur_dl: DisplayList = DisplayList::default();
    blur_dl.reset(Size::new(360.0, 240.0), 1.0);
    blur_dl.push(DrawCommand::PushClip(Rect::new(0.0, 52.0, 360.0, 188.0)));
    blur_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 24.0, 360.0, 120.0),
        radius: CornerRadius::default(),
        blur_radius: 16.0,
    });
    blur_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 72.0, 180.0, 20.0),
        text: VERIFY_PROBE_BLUR_LABEL.to_string(),
        style: blur_text_style,
    });
    blur_dl.push(DrawCommand::PopClip);
    blur_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 14.0, 180.0, 20.0),
        text: VERIFY_PROBE_TOPBAR_TXT.to_string(),
        style: blur_text_style,
    });
    let blur_findings: Vec<UiAnomalyFinding> = UiAnomalyAuditor::audit_backdrop_blur_layering(
        &blur_tree,
        &blur_dl,
        Size::new(360.0, 240.0),
    );
    total_blur_violations += blur_findings.len() as u64;
    let (theme_pairs, min_wcag, _): (u64, f64, u64) = audit_all_thirty_four_themes();
    let mut suite_failed: bool = false;
    if total_errors > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_ANOMALY_ERROR.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_errors.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if multi_viewport && total_warnings > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_ANOMALY_WARNING.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_warnings.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if total_overlaps > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_OVERLAP.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_overlaps.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if total_clipping > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_CLIPPING.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_clipping.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if total_blur_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_BLUR_ZORDER.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_blur_violations.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if theme_pairs < 34 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_THEME_COUNT.to_string(),
            VerifySeverity::Error,
            ">= 34".to_string(),
            theme_pairs.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if min_wcag < VERIFY_DEFAULT_MIN_WCAG_CONTRAST {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_WCAG_CONTRAST.to_string(),
            VerifySeverity::Error,
            format!(">= {:.2}", VERIFY_DEFAULT_MIN_WCAG_CONTRAST),
            format!("{min_wcag:.4}"),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if fullscreen_btn_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_FULLSCREEN_BTN.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            fullscreen_btn_violations.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if total_orphan_buttons > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_ORPHAN_INPUT_BTN.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_orphan_buttons.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if total_interior_voids > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_UI_INTERIOR_VOID.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            total_interior_voids.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    let elapsed_ms: u64 = elapsed_ms_since(started);
    let status: VerifySuiteStatus = if suite_failed {
        VerifySuiteStatus::Fail
    } else {
        VerifySuiteStatus::Pass
    };
    let report: UiConsistencySuiteReport = UiConsistencySuiteReport {
        status,
        elapsed_ms,
        anomaly_error_count: MeasuredValue::measured(total_errors),
        anomaly_warning_count: MeasuredValue::measured(total_warnings),
        overlap_count: MeasuredValue::measured(total_overlaps),
        clipping_overflow_count: MeasuredValue::measured(total_clipping),
        blur_zorder_violation_count: MeasuredValue::measured(total_blur_violations),
        theme_pairs_checked: MeasuredValue::measured(theme_pairs),
        min_wcag_contrast_ratio: MeasuredValue::measured(min_wcag),
        single_fullscreen_button_violations: MeasuredValue::measured(fullscreen_btn_violations),
        orphan_input_button_violations: MeasuredValue::measured(total_orphan_buttons),
        interior_blank_void_count: MeasuredValue::measured(total_interior_voids),
    };
    (report, min_wcag)
}

/// Probes smooth scroll continuity and exact scrollbar thumb grab jump on a real headless `App`.
///
/// # Returns
///
/// - `(u64, f64)` - Tuple `(continuity_violations, max_scrollbar_grab_jump_px)`.
#[must_use]
fn probe_smooth_scroll_and_thumb_grab() -> (u64, f64) {
    reset_verify_reactive_runtime();
    let Ok(mut app) = create_probe_app(
        PlatformKind::MacOs,
        1280,
        720,
        1.0,
        SafeAreaInsets::default(),
    ) else {
        return (1, 999.0);
    };
    let wid: WindowId = app.get_window_state().get_id();
    let sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sc_writer: Rc<Cell<NodeId>> = Rc::clone(&sc_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let sc: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0)),
        );
        let body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1500.0))
                .height(Length::Number(2400.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc, body);
        sc_writer.set(sc);
        sc
    });
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let sc: NodeId = sc_cell.get();
    let mut violations: u64 = 0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(250.0, 200.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 56.0)));
    let immediate_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(sc)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    if immediate_y.abs() > 0.001 {
        violations += 1;
    }
    let mut prev_y: f32 = immediate_y;
    for _ in 0..16usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 60.0);
        let cur_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(sc)
                    .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        );
        if cur_y + 0.001 < prev_y {
            violations += 1;
        }
        prev_y = cur_y;
    }
    if prev_y <= 1.0 {
        violations += 1;
    }
    reset_verify_reactive_runtime();
    let Ok(mut grab_app) = create_probe_app(
        PlatformKind::MacOs,
        1280,
        720,
        1.0,
        SafeAreaInsets::default(),
    ) else {
        return (violations + 1, 999.0);
    };
    let grab_wid: WindowId = grab_app.get_window_state().get_id();
    let grab_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let grab_writer: Rc<Cell<NodeId>> = Rc::clone(&grab_cell);
    let _: NodeId = grab_app.mount(move || {
        let mut ctx: Context = Context::current();
        let scroll_node: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0)),
        );
        let body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(1500.0))
                .height(Length::Number(2400.0))
                .flex_shrink(0.0),
        );
        ctx.append(scroll_node, body);
        grab_writer.set(scroll_node);
        scroll_node
    });
    let _: Result<FrameStats, PlatformError> = grab_app.step_frame();
    let grab_sc: NodeId = grab_cell.get();
    grab_app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(grab_sc, Point::new(240.0, 480.0));
        },
        (),
    );
    let _: Result<FrameStats, PlatformError> = grab_app.step_frame();
    let Some(bounds) = grab_app.get_scene().node_screen_bounds(grab_sc) else {
        return (violations + 1, 999.0);
    };
    let track_margin: f32 = 3.0;
    let corner_inset: f32 = 6.0;
    let track_start: f32 = bounds.get_y() + track_margin;
    let track_len: f32 = (400.0 - track_margin * 2.0 - corner_inset).max(16.0);
    let ratio: f32 = (400.0 / 2400.0_f32).clamp(0.0, 1.0);
    let thumb_len: f32 = (track_len * ratio).clamp(20.0_f32.min(track_len), track_len);
    let frac: f32 = (480.0 / 2000.0_f32).clamp(0.0, 1.0);
    let thumb_start: f32 = track_start + (track_len - thumb_len) * frac;
    let grab_x: f32 = bounds.right() - 2.0;
    let grab_y: f32 = thumb_start + 3.0;
    grab_app.dispatch_window_event(WindowEvent::PointerDown(
        grab_wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(grab_x, grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_grab_y: f32 = grab_app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(grab_sc)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    let jump_px: f64 = f64::from((after_grab_y - 480.0).abs());
    (violations, jump_px)
}

/// Probes `EuvAppShell` route-switch pre-reveal of hidden navigation chrome on mobile scroll.
///
/// # Returns
///
/// - `u64` - Violation count (`0` when hidden chrome cleanly re-reveals on route transition).
#[must_use]
fn probe_route_pre_reveal() -> u64 {
    reset_verify_reactive_runtime();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new(VERIFY_ROUTE_FEED.to_string());
    let Ok(mut app) = create_probe_app(
        PlatformKind::Ios,
        393,
        852,
        2.0,
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
    ) else {
        return 1;
    };
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
        let router: EuvRouter = EuvRouter::new(VERIFY_ROUTE_FEED)
            .route(
                VERIFY_ROUTE_FEED,
                VERIFY_PROBE_FEED_LABEL,
                move |_: &EuvRouteMatch| {
                    let mut rows: Vec<NodeId> = Vec::with_capacity(28);
                    for idx in 0..28usize {
                        let row_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Number(56.0))
                        };
                        let label_str: String = format!("{VERIFY_PROBE_ITEM_PREFIX} {idx}");
                        let row_node: NodeId = view! {
                            row {
                                style: row_style
                                text { { label_str } }
                            }
                        };
                        rows.push(row_node);
                    }
                    let col_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Space::Gap(Length::Number(SPACE_SM))
                    };
                    view! {
                        column {
                            style: col_style
                            ..rows
                        }
                    }
                },
            )
            .route(
                VERIFY_ROUTE_DOCS,
                VERIFY_PROBE_DOCS_LABEL,
                move |_: &EuvRouteMatch| {
                    let docs_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(420.0))
                    };
                    view! {
                        column {
                            style: docs_style
                            text { { VERIFY_PROBE_DOCS_LABEL } }
                        }
                    }
                },
            );
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet = router.outlet(|_: &EuvRouteMatch| {
                view! {
                    text { { VERIFY_PROBE_FALLBACK } }
                }
            });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        let sidebar: NodeId = view! {
            column {
                text { { VERIFY_PROBE_SIDEBAR } }
            }
        };
        let nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new(
                    VERIFY_ROUTE_FEED.to_string(),
                    VERIFY_PROBE_FEED_LABEL.to_string(),
                ),
                EuvNavItem::new(
                    VERIFY_ROUTE_DOCS.to_string(),
                    VERIFY_PROBE_DOCS_LABEL.to_string(),
                ),
            ],
            route_sig,
            tokens,
        )
        .mount();
        EuvAppShell::new(VERIFY_PROBE_NAV_TITLE.to_string(), sidebar, outlet, tokens)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .page_padding(page_pad)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(196.0, 420.0),
    ));
    for _ in 0..8usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 60.0);
    }
    let _: bool = route_sig.set(VERIFY_ROUTE_DOCS.to_string());
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 60.0);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 60.0);
    let nav_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                if let NodeKind::Text(content) = node.get_kind() {
                    content == VERIFY_PROBE_NAV_TITLE
                        && node.style_ref().get_layout().get_display() != Display::None
                        && node.style_ref().get_paint().get_opacity() > 0.5
                } else {
                    false
                }
            })
        },
        false,
    );
    ThemeTokens::set_reduced_motion(false);
    if nav_visible { 0 } else { 1 }
}

/// Probes `EuvWebViewSheet` Frame 0 zero-hitch deferred native attach guarantee.
///
/// # Returns
///
/// - `u64` - Total native WebView dispatches observed on Frame 0 open (must be `0`).
#[must_use]
fn probe_webview_frame0_dispatches() -> u64 {
    reset_verify_reactive_runtime();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let Ok(mut app) = create_probe_app(
        PlatformKind::Ios,
        430,
        844,
        3.0,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ) else {
        return 1;
    };
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new(VERIFY_PROBE_WEBVIEW_URL.to_string());
    let _: NodeId = app.mount(move || {
        view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: VERIFY_PROBE_WEBVIEW_TTL.to_string()
                tokens: tokens
            }
        }
    });
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let _: bool = open_sig.set(true);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(0.0);
    let (opens, updates, closes): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    let frame0_dispatches: u64 = opens + updates + closes;
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
    SystemCapabilities::clear_link_action_history();
    frame0_dispatches
}

/// Probes framebuffer RGB invariance when moving the pointer over a translucent portal overlay.
///
/// # Returns
///
/// - `f64` - Maximum observed per-channel RGB drift (`0.0` when flicker-free).
#[must_use]
fn probe_portal_pointer_move_drift() -> f64 {
    reset_verify_reactive_runtime();
    let Ok(mut app) = create_probe_app(
        PlatformKind::MacOs,
        320,
        240,
        1.0,
        SafeAreaInsets::default(),
    ) else {
        return 255.0;
    };
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Paint::Background(Color::hex(0x0F172A))
        });
        let base_card: NodeId = ctx.view(style! {
            Width::Size(Length::Number(220.0))
            Height::Size(Length::Number(120.0))
            Paint::Background(Color::hex(0x1E293B))
            Paint::Border(Border::new(1.0, Color::hex(0x334155)))
            Paint::Radius(Length::Number(10.0))
        });
        let mut portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(Color::rgba(0, 0, 0, 140))
            Layout::ZIndex(ZIndex::Layer(200))
        };
        let _: &mut LayoutStyle = portal_style
            .get_mut_layout()
            .set_top(Some(0.0))
            .set_left(Some(0.0));
        let portal: NodeId = ctx.portal(portal_style);
        let dialog: NodeId = ctx.view(style! {
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(100.0))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Paint::Background(Color::hex(0x111827))
            Paint::Border(Border::new(1.0, Color::hex(0x475569)))
            Paint::Radius(Length::Number(12.0))
        });
        let label: NodeId = ctx.text(
            VERIFY_PROBE_PORTAL_TXT.to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(dialog, label);
        ctx.append(portal, dialog);
        ctx.append(root, base_card);
        ctx.append(root, portal);
        root
    });
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let baseline_pixels: Vec<u8> = app
        .get_renderer()
        .framebuffer()
        .map(|fb: &Framebuffer| fb.get_pixels().clone())
        .unwrap_or_default();
    if baseline_pixels.is_empty() {
        return 255.0;
    }
    let mut max_drift: f64 = 0.0;
    let pointer_pts: [(f32, f32); 6] = [
        (30.0, 30.0),
        (160.0, 120.0),
        (260.0, 40.0),
        (100.0, 200.0),
        (210.0, 150.0),
        (160.0, 120.0),
    ];
    for (px, py) in pointer_pts.into_iter() {
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 60.0);
        if let Some(fb) = app.get_renderer().framebuffer() {
            let drift: f64 =
                compute_max_rgb_drift(baseline_pixels.as_slice(), fb.get_pixels().as_slice());
            if drift > max_drift {
                max_drift = drift;
            }
        }
    }
    max_drift
}

/// Probes `World3D::create_open_world_city()` continuous Shift boost and NPC traffic deadlock invariants.
///
/// # Returns
///
/// - `(u64, u64)` - Tuple `(boost_dropout_count, npc_deadlock_count)`.
#[must_use]
fn probe_3d_boost_and_npc_traffic() -> (u64, u64) {
    let actions: ActionMap = ActionMap::default();
    let mut world: World3D = World3D::create_open_world_city();
    let mut boost_input: InputState = InputState::new();
    boost_input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let npc_count: usize = world.traffic_vehicle_count();
    let mut npc_start_pos: Vec<(usize, Vec3)> = Vec::with_capacity(npc_count);
    for slot in 0..npc_count {
        if let Some(obj_idx) = world.traffic_vehicle_object_index(slot) {
            let start_pos: Vec3 = world.get_objects()[obj_idx].get_transform().get_position();
            npc_start_pos.push((obj_idx, start_pos));
        }
    }
    let mut boost_dropouts: u64 = 0;
    let mut boost_engaged_once: bool = false;
    for tick in 0..90usize {
        world.step_simulation(1.0 / 60.0, &boost_input, &actions);
        let active: bool = world.player_boost_active();
        if active {
            boost_engaged_once = true;
        } else if boost_engaged_once && tick < 60 && world.player_boost_charge() > 0.05 {
            boost_dropouts += 1;
        }
    }
    if !boost_engaged_once || world.player_speed_mps() <= 5.0 {
        boost_dropouts += 1;
    }
    let mut npc_deadlocks: u64 = 0;
    if npc_start_pos.is_empty() {
        npc_deadlocks += 1;
    }
    for (obj_idx, start_pos) in npc_start_pos.into_iter() {
        let end_pos: Vec3 = world.get_objects()[obj_idx].get_transform().get_position();
        let dx: f32 = end_pos.get_x() - start_pos.get_x();
        let dz: f32 = end_pos.get_z() - start_pos.get_z();
        let dist: f32 = (dx * dx + dz * dz).sqrt();
        if !end_pos.get_x().is_finite()
            || !end_pos.get_y().is_finite()
            || !end_pos.get_z().is_finite()
            || dist < 0.25
        {
            npc_deadlocks += 1;
        }
    }
    (boost_dropouts, npc_deadlocks)
}

/// Mounts a deterministic fullscreen portal probe scene with unified Enter/Exit buttons and `EuvFullscreenContext` parity binding.
///
/// # Arguments
///
/// - `&mut App` - Headless probe application runtime.
/// - `Signal<bool>` - Reactive fullscreen open state signal.
fn mount_fullscreen_verify_probe_scene(app: &mut App, fs_open: Signal<bool>) {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let _: NodeId = app.mount(move || {
        let ctx: Context = Context::current();
        EuvFullscreenContext::bind(&ctx);
        let root_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(palette.get_background())
        };
        let portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Layout::Display(Display::None)
            Interact::PointerEvents(PointerEvents::None)
            Paint::Opacity(Opacity::Number(0.0))
            Paint::Background(palette.get_background())
        };
        let body_style: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Color(palette.get_foreground())
        };
        let enter_sig: Signal<bool> = fs_open;
        let enter_btn: NodeId = EuvFullscreenButton::enter(tokens)
            .on_click(move |_| {
                let _: bool = enter_sig.set_if_changed(true);
            })
            .render();
        let exit_sig: Signal<bool> = fs_open;
        let exit_btn: NodeId = EuvFullscreenButton::exit(tokens)
            .on_click(move |_| {
                let _: bool = exit_sig.set_if_changed(false);
            })
            .render();
        let mut portal_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                { enter_btn }
                portal {
                    node_ref: portal_id
                    style: portal_style
                    { exit_btn }
                    text {
                        style: body_style
                        { VERIFY_PROBE_FS_BODY_TEXT }
                    }
                }
            }
        };
        let scene_handle: SceneHandle = ctx.get_scene().clone();
        let effect_ctx: Context = ctx.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(fs_open, VERIFY_ROUTE_FULLSCREEN, Z_INDEX_FULLSCREEN);
            Effect::new(move || {
                let open_now: bool = fs_open.get();
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node_mut) = tree.get_node_mut(portal_id) {
                            let st: &mut Style = node_mut.get_mut_style();
                            let _: &mut LayoutStyle =
                                st.get_mut_layout().set_display(if open_now {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            let _: &mut PaintStyle = st
                                .get_mut_paint()
                                .set_pointer_events(if open_now {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                })
                                .set_opacity(if open_now { 1.0 } else { 0.0 });
                            tree.mark_dirty(portal_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
                if open_now != prev_open.replace(open_now) {
                    if open_now {
                        if !acquired.replace(true) {
                            let _: bool =
                                EuvFullscreenContext::enter_for_portal(&effect_ctx, portal_id);
                        }
                    } else if acquired.replace(false) {
                        EuvFullscreenContext::exit();
                    }
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    });
}

/// Probes fullscreen enter, OS/Context/portal parity, and realistic multi-frame hold click dismissal on the exit control.
///
/// # Returns
///
/// - `(u64, u64)` - Tuple `(fullscreen_parity_violations, fullscreen_close_click_failures)`.
#[must_use]
fn probe_fullscreen_click_and_parity() -> (u64, u64) {
    reset_verify_reactive_runtime();
    #[cfg(not(target_arch = "wasm32"))]
    EuvFullscreenContext::reset();
    let Ok(mut app) = create_probe_app(
        PlatformKind::MacOs,
        640,
        400,
        1.0,
        SafeAreaInsets::default(),
    ) else {
        return (1, 1);
    };
    let fs_open: Signal<bool> = Signal::new(false);
    mount_fullscreen_verify_probe_scene(&mut app, fs_open);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let mut parity_violations: u64 = 0;
    let mut close_click_failures: u64 = 0;
    let pre_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    parity_violations += pre_report
        .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
        .len() as u64;
    let enter_ok: bool = UiAutomator::new(&mut app)
        .click_button_by_label_realistic(FULLSCREEN_BTN_ENTER_LABEL, 2)
        .is_ok_and(|res: ClickAuditResult| res.passed());
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    if !enter_ok
        || !fs_open.get_untracked()
        || !app.is_immersive_fullscreen()
        || app.get_window_state().get_fullscreen() == FullscreenMode::Windowed
    {
        parity_violations += 1;
    }
    let open_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    parity_violations += open_report
        .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
        .len() as u64;
    parity_violations += open_report
        .findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
        .len() as u64;
    let close_click_ok: bool = UiAutomator::new(&mut app)
        .click_button_by_label_realistic(FULLSCREEN_BTN_EXIT_LABEL, 3)
        .is_ok_and(|res: ClickAuditResult| res.passed());
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    if !close_click_ok || fs_open.get_untracked() {
        close_click_failures += 1;
    }
    if app.is_immersive_fullscreen()
        || app.get_window_state().get_fullscreen() != FullscreenMode::Windowed
    {
        parity_violations += 1;
    }
    let post_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    parity_violations += post_report
        .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
        .len() as u64;
    #[cfg(not(target_arch = "wasm32"))]
    EuvFullscreenContext::reset();
    (parity_violations, close_click_failures)
}

/// Probes fullscreen portal open latency (`p95`), settled static fullscreen idle redraws, and excessive portal backdrop blur count.
///
/// # Returns
///
/// - `(MeasuredValue<f64>, MeasuredValue<u64>, MeasuredValue<u64>)` - Tuple `(fullscreen_open_p95_ms, fullscreen_idle_redraw_count, fullscreen_full_viewport_blur_count)`.
#[must_use]
fn probe_fullscreen_perf_and_idle_settle()
-> (MeasuredValue<f64>, MeasuredValue<u64>, MeasuredValue<u64>) {
    reset_verify_reactive_runtime();
    #[cfg(not(target_arch = "wasm32"))]
    EuvFullscreenContext::reset();
    let Ok(mut app) = create_probe_app(
        PlatformKind::MacOs,
        640,
        400,
        1.0,
        SafeAreaInsets::default(),
    ) else {
        return (
            MeasuredValue::measured(999.0),
            MeasuredValue::measured(1),
            MeasuredValue::measured(1),
        );
    };
    let fs_open: Signal<bool> = Signal::new(false);
    mount_fullscreen_verify_probe_scene(&mut app, fs_open);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let mut open_samples: Vec<f64> = Vec::with_capacity(6);
    for iter_idx in 0..6usize {
        let t0: MonotonicInstant = MonotonicInstant::now();
        let _: bool = fs_open.set_if_changed(true);
        let _: Result<FrameStats, PlatformError> = app.step_frame();
        open_samples.push(t0.elapsed_ms().max(0.001));
        if iter_idx + 1 < 6 {
            let _: bool = fs_open.set_if_changed(false);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
        }
    }
    let open_p95: f64 = percentile_ms(&mut open_samples, 0.95).max(0.001);
    let (viewport, _): (Size, SafeAreaInsets) =
        UiAnomalyAuditor::effective_viewport_and_safe_area(&app);
    let blur_count: u64 = UiAnomalyAuditor::audit_excessive_backdrop_blur(
        app.get_renderer().get_display_list(),
        viewport,
        ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO,
    )
    .len() as u64;
    for _ in 0..6usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(HEADLESS_SETTLE_DT_SECS);
        ReactiveRuntime::flush_effects();
        if !app.has_dirty_scene() {
            break;
        }
    }
    let _: bool = Context::take_frame_needed();
    let _: bool = app.transition_to_idle_if_settled();
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let _: bool = Context::take_frame_needed();
    let mut fs_idle_redraws: u64 = 0;
    for _ in 0..5usize {
        if app.has_pending_work() {
            fs_idle_redraws += 1;
        }
        if let Ok(stats) = app.step_frame()
            && stats.get_pixels_shaded() > 0
        {
            fs_idle_redraws += 1;
        }
    }
    let _: bool = fs_open.set_if_changed(false);
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    #[cfg(not(target_arch = "wasm32"))]
    EuvFullscreenContext::reset();
    (
        MeasuredValue::measured(open_p95),
        MeasuredValue::measured(fs_idle_redraws),
        MeasuredValue::measured(blur_count),
    )
}

/// Runs Suite 2 (`interaction_logic`) covering hover invariance, route reveal, smooth scroll, WebView Frame 0, portal stability, fullscreen parity/click, and 3D boost/NPCs.
///
/// # Arguments
///
/// - `bool` - When `true`, executes only 3D simulation checks (`suite_filter == ThreeD`).
/// - `&mut Vec<VerifyFailure>` - Shared failure accumulator.
///
/// # Returns
///
/// - `InteractionLogicSuiteReport` - Populated interaction suite report.
fn probe_interaction_logic_suite(
    only_3d: bool,
    failures: &mut Vec<VerifyFailure>,
) -> InteractionLogicSuiteReport {
    let started: MonotonicInstant = MonotonicInstant::now();
    let (boost_dropouts, npc_deadlocks): (u64, u64) = probe_3d_boost_and_npc_traffic();
    let mut suite_failed: bool = false;
    if boost_dropouts > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_3D_BOOST.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            boost_dropouts.to_string(),
            VERIFY_ROUTE_3D.to_string(),
            None,
        ));
    }
    if npc_deadlocks > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_3D_NPC.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            npc_deadlocks.to_string(),
            VERIFY_ROUTE_3D.to_string(),
            None,
        ));
    }
    if only_3d {
        let elapsed_ms: u64 = elapsed_ms_since(started);
        let status: VerifySuiteStatus = if suite_failed {
            VerifySuiteStatus::Fail
        } else {
            VerifySuiteStatus::Pass
        };
        return InteractionLogicSuiteReport {
            status,
            elapsed_ms,
            hover_invariance_violations: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            route_pre_reveal_violations: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            smooth_scroll_continuity_violations: MeasuredValue::unobservable(
                VERIFY_REASON_NOT_IN_3D_SUITE,
            ),
            scrollbar_grab_max_jump_px: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            webview_frame0_native_dispatches: MeasuredValue::unobservable(
                VERIFY_REASON_NOT_IN_3D_SUITE,
            ),
            portal_pointer_move_max_rgb_drift: MeasuredValue::unobservable(
                VERIFY_REASON_NOT_IN_3D_SUITE,
            ),
            boost_3d_dropout_count: MeasuredValue::measured(boost_dropouts),
            npc_3d_deadlock_count: MeasuredValue::measured(npc_deadlocks),
            fullscreen_parity_violations: MeasuredValue::unobservable(
                VERIFY_REASON_NOT_IN_3D_SUITE,
            ),
            fullscreen_close_click_failures: MeasuredValue::unobservable(
                VERIFY_REASON_NOT_IN_3D_SUITE,
            ),
        };
    }
    let (_, _, hover_violations): (u64, f64, u64) = audit_all_thirty_four_themes();
    let route_violations: u64 = probe_route_pre_reveal();
    let (scroll_violations, grab_jump_px): (u64, f64) = probe_smooth_scroll_and_thumb_grab();
    let webview_dispatches: u64 = probe_webview_frame0_dispatches();
    let portal_drift: f64 = probe_portal_pointer_move_drift();
    let (fs_parity_violations, fs_close_click_failures): (u64, u64) =
        probe_fullscreen_click_and_parity();
    if hover_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_HOVER_INV.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            hover_violations.to_string(),
            VERIFY_ROUTE_UI.to_string(),
            None,
        ));
    }
    if route_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_ROUTE_REVEAL.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            route_violations.to_string(),
            VERIFY_ROUTE_DOCS.to_string(),
            None,
        ));
    }
    if scroll_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_SCROLL_CONT.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            scroll_violations.to_string(),
            VERIFY_ROUTE_SCROLL.to_string(),
            None,
        ));
    }
    if grab_jump_px > VERIFY_DEFAULT_MAX_SCROLLBAR_GRAB_JUMP_PX {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_SCROLL_JUMP.to_string(),
            VerifySeverity::Error,
            format!("<= {:.4}", VERIFY_DEFAULT_MAX_SCROLLBAR_GRAB_JUMP_PX),
            format!("{grab_jump_px:.4}"),
            VERIFY_ROUTE_SCROLL.to_string(),
            None,
        ));
    }
    if webview_dispatches > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_WEBVIEW_F0.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            webview_dispatches.to_string(),
            VERIFY_ROUTE_WEBVIEW.to_string(),
            None,
        ));
    }
    if portal_drift > 0.0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_PORTAL_DRIFT.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO_F.to_string(),
            format!("{portal_drift:.4}"),
            VERIFY_ROUTE_PORTAL.to_string(),
            None,
        ));
    }
    if fs_parity_violations > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_FS_PARITY.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            fs_parity_violations.to_string(),
            VERIFY_ROUTE_FULLSCREEN.to_string(),
            None,
        ));
    }
    if fs_close_click_failures > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_INTERACTION.to_string(),
            VERIFY_RULE_INT_FS_CLOSE_CLICK.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            fs_close_click_failures.to_string(),
            VERIFY_ROUTE_FULLSCREEN.to_string(),
            None,
        ));
    }
    let elapsed_ms: u64 = elapsed_ms_since(started);
    let status: VerifySuiteStatus = if suite_failed {
        VerifySuiteStatus::Fail
    } else {
        VerifySuiteStatus::Pass
    };
    InteractionLogicSuiteReport {
        status,
        elapsed_ms,
        hover_invariance_violations: MeasuredValue::measured(hover_violations),
        route_pre_reveal_violations: MeasuredValue::measured(route_violations),
        smooth_scroll_continuity_violations: MeasuredValue::measured(scroll_violations),
        scrollbar_grab_max_jump_px: MeasuredValue::measured(grab_jump_px),
        webview_frame0_native_dispatches: MeasuredValue::measured(webview_dispatches),
        portal_pointer_move_max_rgb_drift: MeasuredValue::measured(portal_drift),
        boost_3d_dropout_count: MeasuredValue::measured(boost_dropouts),
        npc_3d_deadlock_count: MeasuredValue::measured(npc_deadlocks),
        fullscreen_parity_violations: MeasuredValue::measured(fs_parity_violations),
        fullscreen_close_click_failures: MeasuredValue::measured(fs_close_click_failures),
    }
}

/// Mounts the deterministic performance benchmark UI card grid inside `app`.
///
/// # Arguments
///
/// - `&mut App` - Target headless application.
/// - `Signal<u32>` - Reactive frame counter signal mutated across benchmark frames.
fn mount_perf_probe_scene(app: &mut App, tick_sig: Signal<u32>) {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let _: NodeId = app.mount(move || {
        let root_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
        };
        let grid_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(3))
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let card_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let label_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Color(palette.get_card_foreground())
        };
        let derived_label: Box<dyn Fn() -> String> =
            Box::new(move || format!("{VERIFY_PROBE_CARD_PREFIX} #{}", tick_sig.get()));
        let mut cards: Vec<NodeId> = Vec::with_capacity(12);
        for idx in 0..12usize {
            let card_label: Box<dyn Fn() -> String> =
                Box::new(move || format!("{VERIFY_PROBE_CARD_PREFIX} {idx} · #{}", tick_sig.get()));
            let card_node: NodeId = view! {
                column {
                    style: card_style
                    text {
                        style: label_style
                        { card_label }
                    }
                    EuvProgress {
                        value: ((idx % 9) as f32 + 1.0) * 0.1
                        tokens: tokens
                    }
                }
            };
            cards.push(card_node);
        }
        view! {
            column {
                style: root_style
                text {
                    style: label_style
                    { derived_label }
                }
                grid {
                    style: grid_style
                    ..cards
                }
            }
        }
    });
}

/// Returns the default verifier version stamped when deserializing legacy v1 reports.
///
/// # Returns
///
/// - `String` - Canonical verifier version string.
#[must_use]
pub(crate) fn default_verifier_version() -> String {
    VERIFY_PROTOCOL_VERIFIER_VERSION.to_string()
}

/// Returns the default maximum live idle RSS budget in bytes.
///
/// # Returns
///
/// - `u64` - Default idle RSS ceiling in bytes.
#[must_use]
pub(crate) const fn default_max_idle_rss_bytes() -> u64 {
    VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES
}

/// Returns the default maximum 95th-percentile long-scroll latency budget in milliseconds.
///
/// # Returns
///
/// - `f64` - Default long-scroll latency ceiling in milliseconds.
#[must_use]
pub(crate) const fn default_max_long_scroll_p95_ms() -> f64 {
    VERIFY_DEFAULT_MAX_LONG_SCROLL_P95_MS
}

/// Returns the default minimum required consecutive soak frames completed without error.
///
/// # Returns
///
/// - `u64` - Default minimum soak frame count.
#[must_use]
pub(crate) const fn default_min_soak_frames() -> u64 {
    VERIFY_DEFAULT_MIN_SOAK_FRAMES
}

/// Returns the default maximum 95th-percentile soak-window frame latency budget in milliseconds.
///
/// # Returns
///
/// - `f64` - Default soak latency ceiling in milliseconds.
#[must_use]
pub(crate) const fn default_max_soak_latency_p95_ms() -> f64 {
    VERIFY_DEFAULT_MAX_SOAK_LATENCY_P95_MS
}

/// Returns a default `Unobservable` `u64` metric for legacy deserialized reports missing newer fields.
///
/// # Returns
///
/// - `MeasuredValue<u64>` - Truthful `Unobservable` metric envelope.
#[must_use]
pub(crate) fn default_unobservable_suite_skipped_u64() -> MeasuredValue<u64> {
    MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED)
}

/// Returns a default `Unobservable` `f64` metric for legacy deserialized reports missing newer fields.
///
/// # Returns
///
/// - `MeasuredValue<f64>` - Truthful `Unobservable` metric envelope.
#[must_use]
pub(crate) fn default_unobservable_suite_skipped_f64() -> MeasuredValue<f64> {
    MeasuredValue::unobservable(VERIFY_REASON_SUITE_SKIPPED)
}

/// Appends a single `perf_non_regression` error failure record.
///
/// # Arguments
///
/// - `&mut Vec<VerifyFailure>` - Target failure list.
/// - `&str` - Canonical rule identifier.
/// - `String` - Expected threshold label.
/// - `String` - Actual measured value label.
fn push_perf_failure(
    failures: &mut Vec<VerifyFailure>,
    rule_id: &str,
    expected: String,
    actual: String,
) {
    failures.push(VerifyFailure::new(
        VERIFY_SUITE_KEY_PERF.to_string(),
        rule_id.to_string(),
        VerifySeverity::Error,
        expected,
        actual,
        VERIFY_ROUTE_PERF.to_string(),
        None,
    ));
}

/// Evaluates measured live idle CPU and RSS values against `tol`, returning `true` if any violation occurred.
///
/// # Arguments
///
/// - `&PerfNonRegressionSuiteReport` - Performance suite report containing optional live idle metrics.
/// - `VerifyBaselineTolerances` - Active tolerance ceilings.
/// - `&mut Vec<VerifyFailure>` - Target failure accumulator.
///
/// # Returns
///
/// - `bool` - `true` when one or more idle resource ceilings were violated.
fn append_perf_idle_resource_failures(
    perf: &PerfNonRegressionSuiteReport,
    tol: VerifyBaselineTolerances,
    failures: &mut Vec<VerifyFailure>,
) -> bool {
    let mut failed: bool = false;
    if let Some(&idle_cpu) = perf.get_idle_cpu_percent().as_measured()
        && idle_cpu > tol.get_max_idle_cpu_percent()
    {
        failed = true;
        push_perf_failure(
            failures,
            VERIFY_RULE_PERF_IDLE_CPU,
            format!("<= {:.2}%", tol.get_max_idle_cpu_percent()),
            format!("{idle_cpu:.4}%"),
        );
    }
    if let Some(&idle_rss) = perf.get_idle_rss_bytes().as_measured()
        && (idle_rss == 0 || idle_rss > tol.get_max_idle_rss_bytes())
    {
        failed = true;
        push_perf_failure(
            failures,
            VERIFY_RULE_PERF_IDLE_RSS,
            format!("1..={} B", tol.get_max_idle_rss_bytes()),
            format!("{idle_rss} B"),
        );
    }
    failed
}

/// Evaluates soak-window frame completion and live node drift invariants, returning `true` on failure.
///
/// # Arguments
///
/// - `u64` - Consecutive soak frames completed without error.
/// - `u64` - Absolute change in live `SceneTree` node count across the soak window.
/// - `u64` - Minimum required completed soak frames.
/// - `&mut Vec<VerifyFailure>` - Target failure accumulator.
///
/// # Returns
///
/// - `bool` - `true` when soak frames were insufficient or live node count drifted.
fn append_perf_soak_failures(
    frames: u64,
    drift: u64,
    min_frames: u64,
    failures: &mut Vec<VerifyFailure>,
) -> bool {
    let mut failed: bool = false;
    if frames < min_frames {
        failed = true;
        push_perf_failure(
            failures,
            VERIFY_RULE_PERF_SOAK_FRAMES,
            format!(">= {min_frames}"),
            frames.to_string(),
        );
    }
    if drift > 0 {
        failed = true;
        push_perf_failure(
            failures,
            VERIFY_RULE_PERF_SOAK_NODE_DRIFT,
            VERIFY_EXPECTED_ZERO.to_string(),
            drift.to_string(),
        );
    }
    failed
}

/// Executes a continuous `VERIFY_SOAK_FRAME_COUNT`-frame soak probe on an already-mounted app.
///
/// # Arguments
///
/// - `&mut App` - Warmed headless probe application.
/// - `Signal<u32>` - Reactive tick counter mutated once per soak frame.
///
/// # Returns
///
/// - `(u64, u64, MeasuredValue<f64>)` - `(frames_completed, live_node_drift, latency_p95_ms)`.
fn run_soak_stability_probe(
    app: &mut App,
    tick_sig: Signal<u32>,
) -> (u64, u64, MeasuredValue<f64>) {
    let start_nodes: usize = app.get_scene().with_read(SceneTree::live_node_count, 0);
    let mut completed: u64 = 0;
    let mut samples: Vec<f64> = Vec::with_capacity(VERIFY_SOAK_FRAME_COUNT as usize);
    for step in 0..VERIFY_SOAK_FRAME_COUNT {
        let t0: MonotonicInstant = MonotonicInstant::now();
        let _: bool = tick_sig.set(step + 100);
        if app.step_frame().is_ok() {
            completed += 1;
        }
        let ms: f64 = t0.elapsed_ms();
        samples.push(ms.max(0.001));
    }
    let end_nodes: usize = app.get_scene().with_read(SceneTree::live_node_count, 0);
    let drift: u64 = end_nodes.abs_diff(start_nodes) as u64;
    let p95: MeasuredValue<f64> = MeasuredValue::measured(percentile_ms(&mut samples, 0.95));
    (completed, drift, p95)
}

/// Measures 95th-percentile frame latency while scrolling across a 200-row vertical `ScrollView`.
///
/// # Returns
///
/// - `MeasuredValue<f64>` - Measured p95 long-scroll frame latency in milliseconds.
#[must_use]
fn probe_long_scroll_latency_p95_ms() -> MeasuredValue<f64> {
    #[cfg(target_arch = "wasm32")]
    let platform: PlatformKind = PlatformKind::Web;
    #[cfg(not(target_arch = "wasm32"))]
    let platform: PlatformKind = PlatformKind::MacOs;
    reset_verify_reactive_runtime();
    let sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mut samples: Vec<f64> = Vec::with_capacity(VERIFY_LONG_SCROLL_MEASURE_STEPS);
    if let Ok(mut app) = create_probe_app(platform, 640, 360, 1.0, SafeAreaInsets::default()) {
        let sc_writer: Rc<Cell<NodeId>> = Rc::clone(&sc_cell);
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = Context::current();
            let sc: NodeId = ctx.scroll_view(
                Style::default()
                    .column()
                    .width(Length::Number(640.0))
                    .height(Length::Number(360.0))
                    .background(COLOR_WHITE),
            );
            for idx in 0..VERIFY_LONG_SCROLL_ROW_COUNT {
                let row: NodeId = ctx.view(
                    Style::default()
                        .width(Length::Number(640.0))
                        .height(Length::Number(32.0))
                        .flex_shrink(0.0),
                );
                let label: NodeId = ctx.text(
                    format!("{VERIFY_PROBE_ITEM_PREFIX} #{idx}"),
                    Style::default(),
                );
                ctx.append(row, label);
                ctx.append(sc, row);
            }
            sc_writer.set(sc);
            sc
        });
        let _: Result<FrameStats, PlatformError> = app.step_frame();
        let sc: NodeId = sc_cell.get();
        let total_steps: usize = VERIFY_LONG_SCROLL_WARMUP_STEPS + VERIFY_LONG_SCROLL_MEASURE_STEPS;
        for step in 0..total_steps {
            let offset_y: f32 = ((step as f32) * 180.0) % 5400.0;
            let t0: MonotonicInstant = MonotonicInstant::now();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(sc, Point::new(0.0, offset_y));
                },
                (),
            );
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            if step >= VERIFY_LONG_SCROLL_WARMUP_STEPS {
                let ms: f64 = t0.elapsed_ms();
                samples.push(ms.max(0.001));
            }
        }
    }
    MeasuredValue::measured(percentile_ms(&mut samples, 0.95).max(0.001))
}

/// Runs Suite 3 (`perf_non_regression`): real cold TTFF, p50/p95/p99 frame latency, long-scroll latency, soak stability, steady-state allocations, and idle settle FPS.
///
/// # Arguments
///
/// - `&mut Vec<VerifyFailure>` - Shared failure accumulator.
///
/// # Returns
///
/// - `PerfNonRegressionSuiteReport` - Populated performance suite report.
fn probe_perf_non_regression_suite(
    failures: &mut Vec<VerifyFailure>,
) -> PerfNonRegressionSuiteReport {
    let started: MonotonicInstant = MonotonicInstant::now();
    let mut soak_frames_val: MeasuredValue<u64> = MeasuredValue::measured(0);
    let mut soak_drift_val: MeasuredValue<u64> = MeasuredValue::measured(0);
    let mut soak_p95_val: MeasuredValue<f64> = MeasuredValue::measured(0.0);
    #[cfg(not(target_arch = "wasm32"))]
    let (probe_platform, probe_w, probe_h, ttff_runs, warm_runs, frame_runs): (
        PlatformKind,
        u32,
        u32,
        usize,
        u32,
        u32,
    ) = (PlatformKind::MacOs, 960, 540, 5, 8, 40);
    #[cfg(target_arch = "wasm32")]
    let (probe_platform, probe_w, probe_h, ttff_runs, warm_runs, frame_runs): (
        PlatformKind,
        u32,
        u32,
        usize,
        u32,
        u32,
    ) = (PlatformKind::Web, 640, 360, 3, 6, 36);
    let (p50_val, p95_val, p99_val, ttff_val): (
        MeasuredValue<f64>,
        MeasuredValue<f64>,
        MeasuredValue<f64>,
        MeasuredValue<f64>,
    ) = {
        let mut ttff_samples: Vec<f64> = Vec::with_capacity(ttff_runs);
        for _ in 0..ttff_runs {
            reset_verify_reactive_runtime();
            let t0: MonotonicInstant = MonotonicInstant::now();
            if let Ok(mut cold_app) = create_probe_app(
                probe_platform,
                probe_w,
                probe_h,
                1.0,
                SafeAreaInsets::default(),
            ) {
                let cold_tick: Signal<u32> = Signal::new(0);
                mount_perf_probe_scene(&mut cold_app, cold_tick);
                let _: Result<FrameStats, PlatformError> = cold_app.step_frame();
                let ms: f64 = t0.elapsed_ms();
                ttff_samples.push(ms.max(0.001));
            }
        }
        let median_ttff: f64 = percentile_ms(&mut ttff_samples, 0.5);
        reset_verify_reactive_runtime();
        let mut frame_samples: Vec<f64> = Vec::with_capacity(frame_runs as usize);
        if let Ok(mut app) = create_probe_app(
            probe_platform,
            probe_w,
            probe_h,
            1.0,
            SafeAreaInsets::default(),
        ) {
            let tick_sig: Signal<u32> = Signal::new(0);
            mount_perf_probe_scene(&mut app, tick_sig);
            for warm in 0..warm_runs {
                let _: bool = tick_sig.set(warm);
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            for step in 0..frame_runs {
                let t0: MonotonicInstant = MonotonicInstant::now();
                let _: bool = tick_sig.set(step + 10);
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                let ms: f64 = t0.elapsed_ms();
                frame_samples.push(ms.max(0.001));
            }
            let (s_frames, s_drift, s_p95): (u64, u64, MeasuredValue<f64>) =
                run_soak_stability_probe(&mut app, tick_sig);
            soak_frames_val = MeasuredValue::measured(s_frames);
            soak_drift_val = MeasuredValue::measured(s_drift);
            soak_p95_val = s_p95;
        }
        let p50: f64 = percentile_ms(&mut frame_samples, 0.50);
        let p95: f64 = percentile_ms(&mut frame_samples, 0.95);
        let p99: f64 = percentile_ms(&mut frame_samples, 0.99);
        (
            MeasuredValue::measured(p50),
            MeasuredValue::measured(p95),
            MeasuredValue::measured(p99),
            MeasuredValue::measured(median_ttff),
        )
    };
    let long_scroll_p95_val: MeasuredValue<f64> = probe_long_scroll_latency_p95_ms();
    reset_verify_reactive_runtime();
    let steady_alloc_val: MeasuredValue<u64> = if is_verify_allocator_installed() {
        let count_sig: Signal<u32> = Signal::new(0);
        let doubled: Memo<u32> = Memo::new(move || count_sig.get().wrapping_mul(2));
        let _: u32 = doubled.get();
        let mut steady_tree: SceneTree = SceneTree::default();
        let steady_root: NodeId = steady_tree.get_root();
        let mut steady_style: Style = Style::default();
        let _: &mut LayoutStyle = steady_style
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_height(Length::Number(180.0));
        steady_tree.set_style(steady_root, steady_style);
        let mut layout_eng: LayoutEngine = LayoutEngine::default();
        let _: LayoutStats = layout_eng.compute(&mut steady_tree, Size::new(320.0, 180.0));
        let alloc_guard: VerifyAllocGuard = VerifyAllocGuard::enter();
        for step in 1..=16u32 {
            let _: bool = count_sig.set(step);
            let _: u32 = doubled.get();
            let _: LayoutStats = layout_eng.compute(&mut steady_tree, Size::new(320.0, 180.0));
        }
        let total_allocs: u64 = alloc_guard.elapsed_allocs();
        drop(alloc_guard);
        MeasuredValue::measured(total_allocs)
    } else {
        MeasuredValue::unobservable(VERIFY_REASON_NO_ALLOCATOR)
    };
    reset_verify_reactive_runtime();
    let (idle_live_fps, idle_present_fps, idle_redraw_count): (f64, f64, u64) =
        if let Ok(mut idle_app) = create_probe_app(
            PlatformKind::MacOs,
            360,
            240,
            1.0,
            SafeAreaInsets::default(),
        ) {
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
            let palette: ThemePalette = tokens.get_palette();
            let _: NodeId = idle_app.mount(move || {
                let idle_sig: Signal<bool> = Context::current().get_is_idle();
                let root_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Paint::Background(palette.get_background())
                };
                let badge_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                };
                let badge_text: Box<dyn Fn() -> String> = Box::new(move || {
                    if idle_sig.get() {
                        VERIFY_PROBE_BADGE_TXT.to_string()
                    } else {
                        VERIFY_PROBE_NAV_TITLE.to_string()
                    }
                });
                view! {
                    column {
                        style: root_style
                        text {
                            style: badge_style
                            { badge_text }
                        }
                    }
                }
            });
            for _ in 0..6usize {
                let _: Result<FrameStats, PlatformError> = idle_app.step_frame();
                ReactiveRuntime::flush_effects();
                if !idle_app.has_dirty_scene() {
                    break;
                }
            }
            let _: bool = Context::take_frame_needed();
            let _: bool = idle_app.transition_to_idle_if_settled();
            let _: Result<FrameStats, PlatformError> = idle_app.step_frame();
            let _: bool = Context::take_frame_needed();
            let mut redraws: u64 = 0;
            for _ in 0..5usize {
                if idle_app.has_pending_work() {
                    redraws += 1;
                }
                if let Ok(stats) = idle_app.step_frame()
                    && stats.get_pixels_shaded() > 0
                {
                    redraws += 1;
                }
            }
            let live_fps: f64 = f64::from(idle_app.get_context().live_fps());
            let pres_fps: f64 = f64::from(idle_app.get_context().present_fps());
            (live_fps, pres_fps, redraws)
        } else {
            (60.0, 60.0, 1)
        };
    let mut suite_failed: bool = false;
    if let Some(&allocs) = steady_alloc_val.as_measured()
        && allocs > VERIFY_DEFAULT_MAX_STEADY_STATE_ALLOCS
    {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_ALLOCS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            allocs.to_string(),
            VERIFY_ROUTE_PERF.to_string(),
            None,
        ));
    }
    if idle_live_fps > VERIFY_DEFAULT_MAX_IDLE_FPS {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_IDLE_LIVE_FPS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO_F.to_string(),
            format!("{idle_live_fps:.4}"),
            VERIFY_ROUTE_PERF.to_string(),
            None,
        ));
    }
    if idle_present_fps > VERIFY_DEFAULT_MAX_IDLE_FPS {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_IDLE_PRES_FPS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO_F.to_string(),
            format!("{idle_present_fps:.4}"),
            VERIFY_ROUTE_PERF.to_string(),
            None,
        ));
    }
    if idle_redraw_count > 0 {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_IDLE_REDRAWS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            idle_redraw_count.to_string(),
            VERIFY_ROUTE_PERF.to_string(),
            None,
        ));
    }
    if let (Some(&s_frames), Some(&s_drift)) =
        (soak_frames_val.as_measured(), soak_drift_val.as_measured())
        && append_perf_soak_failures(s_frames, s_drift, VERIFY_DEFAULT_MIN_SOAK_FRAMES, failures)
    {
        suite_failed = true;
    }
    let (fs_open_p95_val, fs_idle_redraws_val, fs_blur_count_val): (
        MeasuredValue<f64>,
        MeasuredValue<u64>,
        MeasuredValue<u64>,
    ) = probe_fullscreen_perf_and_idle_settle();
    if let Some(&fs_redraws) = fs_idle_redraws_val.as_measured()
        && fs_redraws > 0
    {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_FS_IDLE_REDRAWS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            fs_redraws.to_string(),
            VERIFY_ROUTE_FULLSCREEN.to_string(),
            None,
        ));
    }
    if let Some(&fs_blurs) = fs_blur_count_val.as_measured()
        && fs_blurs > 0
    {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_PERF.to_string(),
            VERIFY_RULE_PERF_FS_BLUR_COUNT.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            fs_blurs.to_string(),
            VERIFY_ROUTE_FULLSCREEN.to_string(),
            None,
        ));
    }
    let elapsed_ms: u64 = elapsed_ms_since(started);
    let status: VerifySuiteStatus = if suite_failed {
        VerifySuiteStatus::Fail
    } else {
        VerifySuiteStatus::Pass
    };
    PerfNonRegressionSuiteReport {
        status,
        elapsed_ms,
        frame_latency_p50_ms: p50_val,
        frame_latency_p95_ms: p95_val,
        frame_latency_p99_ms: p99_val,
        cold_ttff_ms: ttff_val,
        steady_state_alloc_count: steady_alloc_val,
        idle_live_fps: MeasuredValue::measured(idle_live_fps),
        idle_present_fps: MeasuredValue::measured(idle_present_fps),
        idle_redraw_count: MeasuredValue::measured(idle_redraw_count),
        idle_cpu_percent: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_CPU_OS),
        idle_rss_bytes: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_RSS_OS),
        long_scroll_latency_p95_ms: long_scroll_p95_val,
        soak_frames_completed: soak_frames_val,
        soak_live_node_drift: soak_drift_val,
        soak_latency_p95_ms: soak_p95_val,
        fullscreen_open_p95_ms: fs_open_p95_val,
        fullscreen_idle_redraw_count: fs_idle_redraws_val,
        fullscreen_full_viewport_blur_count: fs_blur_count_val,
    }
}

/// Renders the deterministic 2x HiDPI visual probe framebuffer.
///
/// # Returns
///
/// - `Option<Framebuffer>` - Rendered physical RGBA8 framebuffer.
#[must_use]
fn render_hidpi_visual_probe_framebuffer() -> Option<Framebuffer> {
    reset_verify_reactive_runtime();
    let mut app: App = create_probe_app(
        PlatformKind::MacOs,
        VERIFY_VISUAL_PROBE_WIDTH,
        VERIFY_VISUAL_PROBE_HEIGHT,
        VERIFY_VISUAL_PROBE_SCALE,
        SafeAreaInsets::default(),
    )
    .ok()?;
    let _: NodeId = app.mount(|| {
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(Color::new(
                VERIFY_VISUAL_PROBE_CLEAR_RGBA[0],
                VERIFY_VISUAL_PROBE_CLEAR_RGBA[1],
                VERIFY_VISUAL_PROBE_CLEAR_RGBA[2],
                VERIFY_VISUAL_PROBE_CLEAR_RGBA[3],
            ))
        };
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(root_style);
        for (x, y, width, height, rgba) in VERIFY_VISUAL_PROBE_RECTS {
            let rect_style: Style = style! {
                Layout::Position(Position::Absolute)
                Space::Inset(Inset::new(Some(y), None, None, Some(x)))
                Width::Size(Length::Number(width))
                Height::Size(Length::Number(height))
                Paint::Background(Color::new(rgba[0], rgba[1], rgba[2], rgba[3]))
            };
            let rect_node: NodeId = ctx.view(rect_style);
            let _: () = ctx.append(root, rect_node);
        }
        root
    });
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    app.get_renderer().framebuffer().cloned()
}

/// Builds the independent pixel-exact software reference for the geometric HiDPI probe.
///
/// # Returns
///
/// - `Framebuffer` - Deterministic RGBA8 ground-truth framebuffer.
#[must_use]
pub(crate) fn render_hidpi_visual_reference_framebuffer() -> Framebuffer {
    let width: u32 = VERIFY_VISUAL_PROBE_WIDTH * VERIFY_VISUAL_PROBE_SCALE as u32;
    let height: u32 = VERIFY_VISUAL_PROBE_HEIGHT * VERIFY_VISUAL_PROBE_SCALE as u32;
    let mut framebuffer: Framebuffer = Framebuffer::allocate(width, height);
    let pixels: &mut Vec<u8> = framebuffer.get_mut_pixels();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.copy_from_slice(&VERIFY_VISUAL_PROBE_CLEAR_RGBA);
    }
    for (x, y, rect_width, rect_height, rgba) in VERIFY_VISUAL_PROBE_RECTS {
        let x0: u32 = ((x * VERIFY_VISUAL_PROBE_SCALE).round().max(0.0) as u32).min(width);
        let y0: u32 = ((y * VERIFY_VISUAL_PROBE_SCALE).round().max(0.0) as u32).min(height);
        let x1: u32 = (((x + rect_width) * VERIFY_VISUAL_PROBE_SCALE)
            .round()
            .max(0.0) as u32)
            .min(width);
        let y1: u32 = (((y + rect_height) * VERIFY_VISUAL_PROBE_SCALE)
            .round()
            .max(0.0) as u32)
            .min(height);
        for row in y0..y1 {
            let row_start: usize = (row as usize) * (width as usize) * 4;
            for column in x0..x1 {
                let start: usize = row_start + (column as usize) * 4;
                if let Some(dst) = pixels.get_mut(start..start + 4) {
                    dst.copy_from_slice(&rgba);
                }
            }
        }
    }
    framebuffer
}

/// Evaluates a live probe framebuffer against an independent ground-truth reference.
///
/// # Arguments
///
/// - `&Framebuffer` - Independent reference framebuffer.
/// - `&Framebuffer` - Candidate probe framebuffer.
///
/// # Returns
///
/// - `(f64, f64, bool)` - Tuple `(ssim, psnr_db, passed)`.
#[must_use]
pub(crate) fn evaluate_visual_reference_against_probe(
    reference: &Framebuffer,
    probe: &Framebuffer,
) -> (f64, f64, bool) {
    if reference.get_width() != probe.get_width()
        || reference.get_height() != probe.get_height()
        || reference.get_pixels().len() != probe.get_pixels().len()
    {
        return (0.0, 0.0, false);
    }
    let (ssim, psnr_db): (f64, f64) = compute_rgba_ssim_psnr(
        probe.get_pixels().as_slice(),
        reference.get_pixels().as_slice(),
    );
    let passed: bool = ssim >= VERIFY_DEFAULT_MIN_REFERENCE_SSIM
        && psnr_db >= VERIFY_DEFAULT_MIN_REFERENCE_PSNR_DB;
    (ssim, psnr_db, passed)
}

/// Renders the live HiDPI probe and evaluates it against the independent reference.
///
/// # Returns
///
/// - `(f64, f64, bool)` - Tuple `(ssim, psnr_db, passed)`.
#[must_use]
pub(crate) fn evaluate_hidpi_visual_reference_probe() -> (f64, f64, bool) {
    let Some(probe) = render_hidpi_visual_probe_framebuffer() else {
        return (0.0, 0.0, false);
    };
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    evaluate_visual_reference_against_probe(&reference, &probe)
}

/// Probes static-camera 3D temporal anti-flicker luminance variance using `World3D` and `Renderer3D`.
///
/// # Returns
///
/// - `f64` - Maximum frame-to-frame mean luminance variance across consecutive renders.
#[must_use]
fn probe_3d_temporal_flicker_variance() -> f64 {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let _: &mut RenderQualityConfig = cfg
        .set_anti_aliasing(AntiAliasingMode::Tsr)
        .set_upscaler(UpscalerMode::Tsr);
    for _ in 0..8usize {
        let _: ImageBuffer = renderer.render_world_tsr(&mut world, 160, 96, &cfg);
    }
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(3);
    for _ in 0..3usize {
        let img: ImageBuffer = renderer.render_world_tsr(&mut world, 160, 96, &cfg);
        frames.push(img.get_pixels().to_vec());
    }
    compute_temporal_luminance_variance(frames.as_slice())
}

/// Exercises incremental reactive text shrinking and clearing at 1x and 2x scale, verifying zero stale ghost pixels remain relative to a fresh full redraw.
///
/// # Returns
///
/// - `(MeasuredValue<u64>, Option<(Framebuffer, u64)>)` - Total mismatched pixels across scales paired with the first failing framebuffer when non-zero.
#[must_use]
fn probe_ghost_text_transition() -> (MeasuredValue<u64>, Option<(Framebuffer, u64)>) {
    let mut total_mismatched: u64 = 0;
    let mut failing_fb: Option<(Framebuffer, u64)> = None;
    for scale in [1.0_f32, 2.0_f32] {
        reset_verify_reactive_runtime();
        let Ok(mut app) = create_probe_app(
            PlatformKind::Headless,
            360,
            160,
            scale,
            SafeAreaInsets::default(),
        ) else {
            return (
                MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_FRAMEBUFFER),
                None,
            );
        };
        app.set_partial_layout_damage(true);
        let primary_sig: Signal<String> = Signal::new(VERIFY_PROBE_GHOST_LONG.to_string());
        let secondary_sig: Signal<String> = Signal::new(VERIFY_PROBE_GHOST_SECOND.to_string());
        let p_for_mount: Signal<String> = primary_sig;
        let s_for_mount: Signal<String> = secondary_sig;
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = Context::current();
            let root: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(12.0))
                Space::Gap(Length::Number(8.0))
                Paint::Background(COLOR_WHITE)
            });
            let line_style: Style = style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            };
            let first: NodeId = ctx.reactive_text(line_style, move || p_for_mount.get());
            let second: NodeId = ctx.reactive_text(line_style, move || s_for_mount.get());
            ctx.append(root, first);
            ctx.append(root, second);
            root
        });
        if app.step_frame().is_err() {
            return (
                MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_FRAMEBUFFER),
                None,
            );
        }
        let Ok(diff_rep) = UiAnomalyAuditor::audit_update_no_ghost_pixels(
            &mut app,
            ANOMALY_DEFAULT_GHOST_CHANNEL_TOLERANCE,
            move |_live: &mut App| {
                let _: bool = primary_sig.set(VERIFY_PROBE_GHOST_SHORT.to_string());
                let _: bool = secondary_sig.set(String::new());
            },
        ) else {
            return (
                MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_FRAMEBUFFER),
                None,
            );
        };
        let mismatches: u64 = diff_rep.get_total_mismatched_pixels() as u64;
        total_mismatched = total_mismatched.saturating_add(mismatches);
        if mismatches > 0
            && failing_fb.is_none()
            && let Some(fb) = app.get_renderer().framebuffer().cloned()
        {
            failing_fb = Some((fb, diff_rep.get_frame_id()));
        }
    }
    (MeasuredValue::measured(total_mismatched), failing_fb)
}

/// Captures a fail-only diagnostic PPM once from `current` on native targets, reusing any already-written path.
///
/// # Arguments
///
/// - `Option<&Framebuffer>` - Optional failing framebuffer snapshot.
/// - `&mut Option<String>` - Cached artifact path slot.
///
/// # Returns
///
/// - `Option<String>` - Written artifact path on native targets, or `None` on wasm32 or missing framebuffer.
#[must_use]
fn capture_cached_fail_artifact(
    current: Option<&Framebuffer>,
    cache: &mut Option<String>,
) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if cache.is_none()
            && let Some(fb) = current
        {
            *cache = write_fail_only_diagnostic_ppm(fb, 0);
        }
        cache.clone()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _: (Option<&Framebuffer>, &Option<String>) = (current, cache);
        None
    }
}

/// Runs Suite 4 (`visual_quality`): HiDPI sharpness, WCAG floor, 3D temporal anti-flicker, SSIM/PSNR, ghost-text transition check, and truthful live-only GPU/console slots.
///
/// # Arguments
///
/// - `bool` - When `true`, executes only 3D temporal anti-flicker (`suite_filter == ThreeD`).
/// - `Option<f64>` - Precomputed 34-theme WCAG contrast floor from Suite 1 if already measured.
/// - `&mut Vec<VerifyFailure>` - Shared failure accumulator.
///
/// # Returns
///
/// - `VisualQualitySuiteReport` - Populated visual quality suite report.
fn probe_visual_quality_suite(
    only_3d: bool,
    cached_wcag_floor: Option<f64>,
    failures: &mut Vec<VerifyFailure>,
) -> VisualQualitySuiteReport {
    let started: MonotonicInstant = MonotonicInstant::now();
    let flicker_var: f64 = probe_3d_temporal_flicker_variance();
    let mut suite_failed: bool = false;
    if flicker_var > VERIFY_DEFAULT_MAX_TEMPORAL_3D_FLICKER_VAR {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_3D_FLICKER.to_string(),
            VerifySeverity::Error,
            format!("<= {:.4}", VERIFY_DEFAULT_MAX_TEMPORAL_3D_FLICKER_VAR),
            format!("{flicker_var:.4}"),
            VERIFY_ROUTE_3D.to_string(),
            None,
        ));
    }
    if only_3d {
        let elapsed_ms: u64 = elapsed_ms_since(started);
        let status: VerifySuiteStatus = if suite_failed {
            VerifySuiteStatus::Fail
        } else {
            VerifySuiteStatus::Pass
        };
        return VisualQualitySuiteReport {
            status,
            elapsed_ms,
            hidpi_sharpness_score: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            wcag_contrast_floor: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            temporal_3d_flicker_variance: MeasuredValue::measured(flicker_var),
            reference_ssim: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            reference_psnr_db: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
            gpu_validation_errors: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_NO_GPU),
            console_errors: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_NO_CONSOLE),
            stale_ghost_pixel_count: MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE),
        };
    }
    let wcag_floor: f64 = cached_wcag_floor.unwrap_or_else(|| audit_all_thirty_four_themes().1);
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    let current: Option<Framebuffer> = render_hidpi_visual_probe_framebuffer();
    let (sharpness, ssim, psnr_db): (f64, f64, f64) = match current.as_ref() {
        Some(cur_fb) => {
            let sharp: f64 = compute_framebuffer_sharpness(cur_fb);
            let (s_val, p_val, _passed): (f64, f64, bool) =
                evaluate_visual_reference_against_probe(&reference, cur_fb);
            (sharp, s_val, p_val)
        }
        None => (0.0, 0.0, 0.0),
    };
    let mut fail_artifact: Option<String> = None;
    if sharpness < VERIFY_DEFAULT_MIN_HIDPI_SHARPNESS_SCORE {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_SHARPNESS.to_string(),
            VerifySeverity::Error,
            format!(">= {:.2}", VERIFY_DEFAULT_MIN_HIDPI_SHARPNESS_SCORE),
            format!("{sharpness:.4}"),
            VERIFY_ROUTE_VISUAL.to_string(),
            capture_cached_fail_artifact(current.as_ref(), &mut fail_artifact),
        ));
    }
    if wcag_floor < VERIFY_DEFAULT_MIN_WCAG_CONTRAST {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_CONTRAST.to_string(),
            VerifySeverity::Error,
            format!(">= {:.2}", VERIFY_DEFAULT_MIN_WCAG_CONTRAST),
            format!("{wcag_floor:.4}"),
            VERIFY_ROUTE_VISUAL.to_string(),
            None,
        ));
    }
    if ssim < VERIFY_DEFAULT_MIN_REFERENCE_SSIM {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_SSIM.to_string(),
            VerifySeverity::Error,
            format!(">= {:.4}", VERIFY_DEFAULT_MIN_REFERENCE_SSIM),
            format!("{ssim:.4}"),
            VERIFY_ROUTE_VISUAL.to_string(),
            capture_cached_fail_artifact(current.as_ref(), &mut fail_artifact),
        ));
    }
    if psnr_db < VERIFY_DEFAULT_MIN_REFERENCE_PSNR_DB {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_PSNR.to_string(),
            VerifySeverity::Error,
            format!(">= {:.2}", VERIFY_DEFAULT_MIN_REFERENCE_PSNR_DB),
            format!("{psnr_db:.4}"),
            VERIFY_ROUTE_VISUAL.to_string(),
            capture_cached_fail_artifact(current.as_ref(), &mut fail_artifact),
        ));
    }
    let (stale_ghost_pixel_count, ghost_fail_fb): (MeasuredValue<u64>, Option<(Framebuffer, u64)>) =
        probe_ghost_text_transition();
    if let Some(&ghost_px) = stale_ghost_pixel_count.as_measured()
        && ghost_px > 0
    {
        suite_failed = true;
        #[cfg(not(target_arch = "wasm32"))]
        let ghost_artifact: Option<String> = ghost_fail_fb
            .as_ref()
            .and_then(|(fb, fid): &(Framebuffer, u64)| write_fail_only_diagnostic_ppm(fb, *fid));
        #[cfg(target_arch = "wasm32")]
        let ghost_artifact: Option<String> = {
            let _: &Option<(Framebuffer, u64)> = &ghost_fail_fb;
            None
        };
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_GHOST_PIXELS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            ghost_px.to_string(),
            VERIFY_ROUTE_VISUAL.to_string(),
            ghost_artifact,
        ));
    } else if !stale_ghost_pixel_count.is_measured() {
        suite_failed = true;
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_VISUAL.to_string(),
            VERIFY_RULE_VIS_GHOST_PIXELS.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_ZERO.to_string(),
            stale_ghost_pixel_count
                .unobservable_reason()
                .unwrap_or(VERIFY_REASON_LIVE_NO_FRAMEBUFFER)
                .to_string(),
            VERIFY_ROUTE_VISUAL.to_string(),
            None,
        ));
    }
    let elapsed_ms: u64 = elapsed_ms_since(started);
    let status: VerifySuiteStatus = if suite_failed {
        VerifySuiteStatus::Fail
    } else {
        VerifySuiteStatus::Pass
    };
    VisualQualitySuiteReport {
        status,
        elapsed_ms,
        hidpi_sharpness_score: MeasuredValue::measured(sharpness),
        wcag_contrast_floor: MeasuredValue::measured(wcag_floor),
        temporal_3d_flicker_variance: MeasuredValue::measured(flicker_var),
        reference_ssim: MeasuredValue::measured(ssim),
        reference_psnr_db: MeasuredValue::measured(psnr_db),
        gpu_validation_errors: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_NO_GPU),
        console_errors: MeasuredValue::unobservable(VERIFY_REASON_HEADLESS_NO_CONSOLE),
        stale_ghost_pixel_count,
    }
}

/// Evaluates a `VerifyProtocolReportV1` against a versioned `VerifyBaselineV1` and returns structured regression failures.
///
/// # Arguments
///
/// - `&VerifyProtocolReportV1` - Emitted verification protocol report.
/// - `&VerifyBaselineV1` - Reference baseline document with tolerances and reference metrics.
///
/// # Returns
///
/// - `Vec<VerifyFailure>` - All baseline regression or threshold failures (empty on clean pass).
#[must_use]
pub(crate) fn evaluate_against_baseline(
    report: &VerifyProtocolReportV1,
    baseline: &VerifyBaselineV1,
) -> Vec<VerifyFailure> {
    let mut reg_failures: Vec<VerifyFailure> = Vec::new();
    let tol: VerifyBaselineTolerances = baseline.get_tolerances();
    let base: VerifyBaselineMetrics = baseline.get_metrics();
    let suites: &VerifySuitesReport = report.get_suites();
    let ui: &UiConsistencySuiteReport = suites.get_ui_consistency();
    if ui.get_status() != VerifySuiteStatus::Skipped {
        let ui_zero_checks: [(&str, &MeasuredValue<u64>); 7] = [
            (VERIFY_RULE_UI_ANOMALY_ERROR, ui.get_anomaly_error_count()),
            (VERIFY_RULE_UI_OVERLAP, ui.get_overlap_count()),
            (VERIFY_RULE_UI_CLIPPING, ui.get_clipping_overflow_count()),
            (
                VERIFY_RULE_UI_BLUR_ZORDER,
                ui.get_blur_zorder_violation_count(),
            ),
            (
                VERIFY_RULE_UI_FULLSCREEN_BTN,
                ui.get_single_fullscreen_button_violations(),
            ),
            (
                VERIFY_RULE_UI_ORPHAN_INPUT_BTN,
                ui.get_orphan_input_button_violations(),
            ),
            (
                VERIFY_RULE_UI_INTERIOR_VOID,
                ui.get_interior_blank_void_count(),
            ),
        ];
        for (rule_id, metric) in ui_zero_checks.into_iter() {
            if let Some(&val) = metric.as_measured()
                && val > 0
            {
                reg_failures.push(VerifyFailure::new(
                    VERIFY_SUITE_KEY_UI.to_string(),
                    rule_id.to_string(),
                    VerifySeverity::Error,
                    VERIFY_EXPECTED_ZERO.to_string(),
                    val.to_string(),
                    VERIFY_ROUTE_UI.to_string(),
                    None,
                ));
            }
        }
        if let Some(&contrast_val) = ui.get_min_wcag_contrast_ratio().as_measured()
            && contrast_val < tol.get_min_wcag_contrast_ratio()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_UI.to_string(),
                VERIFY_RULE_UI_WCAG_CONTRAST.to_string(),
                VerifySeverity::Error,
                format!(">= {:.2}", tol.get_min_wcag_contrast_ratio()),
                format!("{contrast_val:.4}"),
                VERIFY_ROUTE_UI.to_string(),
                None,
            ));
        }
    }
    let inter: &InteractionLogicSuiteReport = suites.get_interaction_logic();
    if inter.get_status() != VerifySuiteStatus::Skipped {
        let int_zero_checks: [(&str, &MeasuredValue<u64>, &str); 8] = [
            (
                VERIFY_RULE_INT_HOVER_INV,
                inter.get_hover_invariance_violations(),
                VERIFY_ROUTE_UI,
            ),
            (
                VERIFY_RULE_INT_ROUTE_REVEAL,
                inter.get_route_pre_reveal_violations(),
                VERIFY_ROUTE_DOCS,
            ),
            (
                VERIFY_RULE_INT_SCROLL_CONT,
                inter.get_smooth_scroll_continuity_violations(),
                VERIFY_ROUTE_SCROLL,
            ),
            (
                VERIFY_RULE_INT_WEBVIEW_F0,
                inter.get_webview_frame0_native_dispatches(),
                VERIFY_ROUTE_WEBVIEW,
            ),
            (
                VERIFY_RULE_INT_3D_BOOST,
                inter.get_boost_3d_dropout_count(),
                VERIFY_ROUTE_3D,
            ),
            (
                VERIFY_RULE_INT_3D_NPC,
                inter.get_npc_3d_deadlock_count(),
                VERIFY_ROUTE_3D,
            ),
            (
                VERIFY_RULE_INT_FS_PARITY,
                inter.get_fullscreen_parity_violations(),
                VERIFY_ROUTE_FULLSCREEN,
            ),
            (
                VERIFY_RULE_INT_FS_CLOSE_CLICK,
                inter.get_fullscreen_close_click_failures(),
                VERIFY_ROUTE_FULLSCREEN,
            ),
        ];
        for (rule_id, metric, route) in int_zero_checks.into_iter() {
            if let Some(&val) = metric.as_measured()
                && val > 0
            {
                reg_failures.push(VerifyFailure::new(
                    VERIFY_SUITE_KEY_INTERACTION.to_string(),
                    rule_id.to_string(),
                    VerifySeverity::Error,
                    VERIFY_EXPECTED_ZERO.to_string(),
                    val.to_string(),
                    route.to_string(),
                    None,
                ));
            }
        }
        if let Some(&jump_val) = inter.get_scrollbar_grab_max_jump_px().as_measured()
            && jump_val > tol.get_max_scrollbar_grab_jump_px()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_INTERACTION.to_string(),
                VERIFY_RULE_INT_SCROLL_JUMP.to_string(),
                VerifySeverity::Error,
                format!("<= {:.4}", tol.get_max_scrollbar_grab_jump_px()),
                format!("{jump_val:.4}"),
                VERIFY_ROUTE_SCROLL.to_string(),
                None,
            ));
        }
        if let Some(&drift_val) = inter.get_portal_pointer_move_max_rgb_drift().as_measured()
            && drift_val > 0.0
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_INTERACTION.to_string(),
                VERIFY_RULE_INT_PORTAL_DRIFT.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO_F.to_string(),
                format!("{drift_val:.4}"),
                VERIFY_ROUTE_PORTAL.to_string(),
                None,
            ));
        }
    }
    let perf: &PerfNonRegressionSuiteReport = suites.get_perf_non_regression();
    if perf.get_status() != VerifySuiteStatus::Skipped {
        let factor: f64 = 1.0 + tol.get_latency_regression_pct() / 100.0;
        let lat_checks: [(&str, &MeasuredValue<f64>, f64); 4] = [
            (
                VERIFY_RULE_PERF_P50,
                perf.get_frame_latency_p50_ms(),
                base.get_frame_latency_p50_ms(),
            ),
            (
                VERIFY_RULE_PERF_P95,
                perf.get_frame_latency_p95_ms(),
                base.get_frame_latency_p95_ms(),
            ),
            (
                VERIFY_RULE_PERF_P99,
                perf.get_frame_latency_p99_ms(),
                base.get_frame_latency_p99_ms(),
            ),
            (
                VERIFY_RULE_PERF_TTFF,
                perf.get_cold_ttff_ms(),
                base.get_cold_ttff_ms(),
            ),
        ];
        for (rule_id, metric, ref_ms) in lat_checks.into_iter() {
            if let Some(&actual_ms) = metric.as_measured() {
                let limit_ms: f64 = ref_ms * factor;
                if actual_ms <= 0.0 || (ref_ms > 0.0 && actual_ms > limit_ms) {
                    reg_failures.push(VerifyFailure::new(
                        VERIFY_SUITE_KEY_PERF.to_string(),
                        rule_id.to_string(),
                        VerifySeverity::Error,
                        format!(
                            "<= {limit_ms:.4} ms (+{:.1}% over baseline {ref_ms:.4} ms)",
                            tol.get_latency_regression_pct()
                        ),
                        format!("{actual_ms:.4} ms"),
                        VERIFY_ROUTE_PERF.to_string(),
                        None,
                    ));
                }
            }
        }
        if let Some(&allocs) = perf.get_steady_state_alloc_count().as_measured()
            && allocs > tol.get_max_steady_state_allocs()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_PERF.to_string(),
                VERIFY_RULE_PERF_ALLOCS.to_string(),
                VerifySeverity::Error,
                format!("<= {}", tol.get_max_steady_state_allocs()),
                allocs.to_string(),
                VERIFY_ROUTE_PERF.to_string(),
                None,
            ));
        }
        if let Some(&live_fps) = perf.get_idle_live_fps().as_measured()
            && live_fps > tol.get_max_idle_fps()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_PERF.to_string(),
                VERIFY_RULE_PERF_IDLE_LIVE_FPS.to_string(),
                VerifySeverity::Error,
                format!("<= {:.2}", tol.get_max_idle_fps()),
                format!("{live_fps:.4}"),
                VERIFY_ROUTE_PERF.to_string(),
                None,
            ));
        }
        if let Some(&pres_fps) = perf.get_idle_present_fps().as_measured()
            && pres_fps > tol.get_max_idle_fps()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_PERF.to_string(),
                VERIFY_RULE_PERF_IDLE_PRES_FPS.to_string(),
                VerifySeverity::Error,
                format!("<= {:.2}", tol.get_max_idle_fps()),
                format!("{pres_fps:.4}"),
                VERIFY_ROUTE_PERF.to_string(),
                None,
            ));
        }
        let _: bool = append_perf_idle_resource_failures(perf, tol, &mut reg_failures);
        for (rule_id, metric, max_ms) in [
            (
                VERIFY_RULE_PERF_LONG_SCROLL_P95,
                perf.get_long_scroll_latency_p95_ms(),
                tol.get_max_long_scroll_latency_p95_ms(),
            ),
            (
                VERIFY_RULE_PERF_SOAK_P95,
                perf.get_soak_latency_p95_ms(),
                tol.get_max_soak_latency_p95_ms(),
            ),
        ] {
            if let Some(&actual_ms) = metric.as_measured()
                && (actual_ms <= 0.0 || !actual_ms.is_finite() || actual_ms > max_ms)
            {
                push_perf_failure(
                    &mut reg_failures,
                    rule_id,
                    format!("<= {max_ms:.2} ms"),
                    format!("{actual_ms:.4} ms"),
                );
            }
        }
        let soak_frames_val: u64 = perf
            .get_soak_frames_completed()
            .as_measured()
            .copied()
            .unwrap_or(tol.get_min_soak_frames());
        let soak_drift_val: u64 = perf
            .get_soak_live_node_drift()
            .as_measured()
            .copied()
            .unwrap_or(0);
        let _: bool = append_perf_soak_failures(
            soak_frames_val,
            soak_drift_val,
            tol.get_min_soak_frames(),
            &mut reg_failures,
        );
        if let Some(&fs_open_ms) = perf.get_fullscreen_open_p95_ms().as_measured()
            && (fs_open_ms <= 0.0 || !fs_open_ms.is_finite())
        {
            push_perf_failure(
                &mut reg_failures,
                VERIFY_RULE_PERF_FS_OPEN_P95,
                VERIFY_EXPECTED_ZERO_F.to_string(),
                format!("{fs_open_ms:.4} ms"),
            );
        }
        if let Some(&fs_redraws) = perf.get_fullscreen_idle_redraw_count().as_measured()
            && fs_redraws > 0
        {
            push_perf_failure(
                &mut reg_failures,
                VERIFY_RULE_PERF_FS_IDLE_REDRAWS,
                VERIFY_EXPECTED_ZERO.to_string(),
                fs_redraws.to_string(),
            );
        }
        if let Some(&fs_blurs) = perf.get_fullscreen_full_viewport_blur_count().as_measured()
            && fs_blurs > 0
        {
            push_perf_failure(
                &mut reg_failures,
                VERIFY_RULE_PERF_FS_BLUR_COUNT,
                VERIFY_EXPECTED_ZERO.to_string(),
                fs_blurs.to_string(),
            );
        }
    }
    let vis: &VisualQualitySuiteReport = suites.get_visual_quality();
    if vis.get_status() != VerifySuiteStatus::Skipped {
        if let Some(&sharp) = vis.get_hidpi_sharpness_score().as_measured() {
            let base_floor: f64 =
                base.get_hidpi_sharpness_score() * (1.0 - tol.get_max_sharpness_drop_pct() / 100.0);
            let effective_floor: f64 = tol.get_min_hidpi_sharpness_score().max(base_floor);
            if sharp < effective_floor {
                reg_failures.push(VerifyFailure::new(
                    VERIFY_SUITE_KEY_VISUAL.to_string(),
                    VERIFY_RULE_VIS_SHARPNESS.to_string(),
                    VerifySeverity::Error,
                    format!(">= {effective_floor:.4}"),
                    format!("{sharp:.4}"),
                    VERIFY_ROUTE_VISUAL.to_string(),
                    None,
                ));
            }
        }
        if let Some(&contrast_floor) = vis.get_wcag_contrast_floor().as_measured()
            && contrast_floor < tol.get_min_wcag_contrast_ratio()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_CONTRAST.to_string(),
                VerifySeverity::Error,
                format!(">= {:.2}", tol.get_min_wcag_contrast_ratio()),
                format!("{contrast_floor:.4}"),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
        if let Some(&flicker) = vis.get_temporal_3d_flicker_variance().as_measured()
            && flicker > tol.get_max_temporal_3d_flicker_variance()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_3D_FLICKER.to_string(),
                VerifySeverity::Error,
                format!("<= {:.4}", tol.get_max_temporal_3d_flicker_variance()),
                format!("{flicker:.4}"),
                VERIFY_ROUTE_3D.to_string(),
                None,
            ));
        }
        if let Some(&ssim) = vis.get_reference_ssim().as_measured()
            && ssim < tol.get_min_reference_ssim()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_SSIM.to_string(),
                VerifySeverity::Error,
                format!(">= {:.4}", tol.get_min_reference_ssim()),
                format!("{ssim:.4}"),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
        if let Some(&psnr) = vis.get_reference_psnr_db().as_measured()
            && psnr < tol.get_min_reference_psnr_db()
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_PSNR.to_string(),
                VerifySeverity::Error,
                format!(">= {:.2}", tol.get_min_reference_psnr_db()),
                format!("{psnr:.4}"),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
        if let Some(&gpu_errs) = vis.get_gpu_validation_errors().as_measured()
            && gpu_errs > 0
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_GPU_ERRORS.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO.to_string(),
                gpu_errs.to_string(),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
        if let Some(&console_errs) = vis.get_console_errors().as_measured()
            && console_errs > 0
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_CONSOLE_ERRORS.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO.to_string(),
                console_errs.to_string(),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
        if let Some(&ghost_px) = vis.get_stale_ghost_pixel_count().as_measured()
            && ghost_px > 0
        {
            reg_failures.push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_GHOST_PIXELS.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO.to_string(),
                ghost_px.to_string(),
                VERIFY_ROUTE_VISUAL.to_string(),
                None,
            ));
        }
    }
    reg_failures
}

/// Applies `evaluate_against_baseline` onto `report`, appending unique failures and updating suite statuses and overall verdict.
///
/// # Arguments
///
/// - `&mut VerifyProtocolReportV1` - Mutable report to evaluate.
/// - `&VerifyBaselineV1` - Reference baseline document.
pub(crate) fn apply_baseline_evaluation(
    report: &mut VerifyProtocolReportV1,
    baseline: &VerifyBaselineV1,
) {
    let reg_failures: Vec<VerifyFailure> = evaluate_against_baseline(report, baseline);
    for failure in reg_failures.into_iter() {
        let already_recorded: bool =
            report
                .get_failures()
                .iter()
                .any(|existing: &VerifyFailure| {
                    existing.get_suite() == failure.get_suite()
                        && existing.get_rule_id() == failure.get_rule_id()
                });
        if !already_recorded {
            let suite_name: String = failure.get_suite().clone();
            report.get_mut_failures().push(failure);
            if suite_name == VERIFY_SUITE_KEY_UI {
                let _: &mut UiConsistencySuiteReport = report
                    .get_mut_suites()
                    .get_mut_ui_consistency()
                    .set_status(VerifySuiteStatus::Fail);
            } else if suite_name == VERIFY_SUITE_KEY_INTERACTION {
                let _: &mut InteractionLogicSuiteReport = report
                    .get_mut_suites()
                    .get_mut_interaction_logic()
                    .set_status(VerifySuiteStatus::Fail);
            } else if suite_name == VERIFY_SUITE_KEY_PERF {
                let _: &mut PerfNonRegressionSuiteReport = report
                    .get_mut_suites()
                    .get_mut_perf_non_regression()
                    .set_status(VerifySuiteStatus::Fail);
            } else if suite_name == VERIFY_SUITE_KEY_VISUAL {
                let _: &mut VisualQualitySuiteReport = report
                    .get_mut_suites()
                    .get_mut_visual_quality()
                    .set_status(VerifySuiteStatus::Fail);
            }
        }
    }
    let has_errors: bool = report
        .get_failures()
        .iter()
        .any(|item: &VerifyFailure| item.get_severity() == VerifySeverity::Error);
    let any_failed: bool = report.get_suites().get_ui_consistency().get_status()
        == VerifySuiteStatus::Fail
        || report.get_suites().get_interaction_logic().get_status() == VerifySuiteStatus::Fail
        || report.get_suites().get_perf_non_regression().get_status() == VerifySuiteStatus::Fail
        || report.get_suites().get_visual_quality().get_status() == VerifySuiteStatus::Fail;
    if has_errors || any_failed {
        let _: &mut VerifyProtocolReportV1 = report.set_verdict(VerifyVerdict::Fail);
    }
}

/// Built-in Rust validator mirroring `validate_verify_protocol.py` for offline truthfulness and non-regression enforcement.
///
/// # Arguments
///
/// - `&VerifyProtocolReportV1` - Candidate report.
/// - `Option<&VerifyBaselineV1>` - Optional baseline document.
///
/// # Returns
///
/// - `Vec<String>` - List of validation errors (empty when 100% valid).
#[must_use]
pub(crate) fn validate_verify_report_structure(
    report: &VerifyProtocolReportV1,
    baseline: Option<&VerifyBaselineV1>,
) -> Vec<String> {
    let mut errs: Vec<String> = Vec::new();
    if report.get_schema_version() != VERIFY_PROTOCOL_SCHEMA_V1 {
        errs.push(format!(
            "schema_version mismatch: expected {VERIFY_PROTOCOL_SCHEMA_V1}, got {}",
            report.get_schema_version()
        ));
    }
    if report.get_verifier_version().trim().is_empty() {
        errs.push(VERIFY_ERR_VERIFIER_VERSION_EMPTY.to_string());
    }
    if report.get_commit_sha().trim().is_empty() {
        errs.push("commit_sha must not be empty".to_string());
    }
    if report.get_platform().trim().is_empty() {
        errs.push("platform must not be empty".to_string());
    }
    let filter: VerifySuiteFilter = report.get_suite_filter();
    let mode: VerifyExecutionMode = report.get_execution_mode();
    let suites: &VerifySuitesReport = report.get_suites();
    if filter.includes_ui()
        && suites.get_ui_consistency().get_status() == VerifySuiteStatus::Skipped
    {
        errs.push(format!(
            "ui_consistency cannot be skipped for suite_filter={}",
            filter.as_str()
        ));
    }
    if filter.includes_interaction()
        && suites.get_interaction_logic().get_status() == VerifySuiteStatus::Skipped
    {
        errs.push(format!(
            "interaction_logic cannot be skipped for suite_filter={}",
            filter.as_str()
        ));
    }
    if filter.includes_perf()
        && suites.get_perf_non_regression().get_status() == VerifySuiteStatus::Skipped
    {
        errs.push(format!(
            "perf_non_regression cannot be skipped for suite_filter={}",
            filter.as_str()
        ));
    }
    if filter.includes_visual()
        && suites.get_visual_quality().get_status() == VerifySuiteStatus::Skipped
    {
        errs.push(format!(
            "visual_quality cannot be skipped for suite_filter={}",
            filter.as_str()
        ));
    }
    if mode == VerifyExecutionMode::HeadlessCpu {
        if suites
            .get_perf_non_regression()
            .get_idle_cpu_percent()
            .is_measured()
        {
            errs.push("idle_cpu_percent cannot be measured in headless_cpu mode".to_string());
        }
        if suites
            .get_perf_non_regression()
            .get_idle_rss_bytes()
            .is_measured()
        {
            errs.push(VERIFY_ERR_IDLE_RSS_HEADLESS.to_string());
        }
        if suites
            .get_visual_quality()
            .get_gpu_validation_errors()
            .is_measured()
        {
            errs.push("gpu_validation_errors cannot be measured in headless_cpu mode".to_string());
        }
        if suites
            .get_visual_quality()
            .get_console_errors()
            .is_measured()
        {
            errs.push("console_errors cannot be measured in headless_cpu mode".to_string());
        }
    }
    if suites.get_perf_non_regression().get_status() != VerifySuiteStatus::Skipped {
        let perf: &PerfNonRegressionSuiteReport = suites.get_perf_non_regression();
        for (label, val) in [
            (VERIFY_METRIC_LABEL_P50, perf.get_frame_latency_p50_ms()),
            (VERIFY_METRIC_LABEL_P95, perf.get_frame_latency_p95_ms()),
            (VERIFY_METRIC_LABEL_P99, perf.get_frame_latency_p99_ms()),
            (VERIFY_METRIC_LABEL_TTFF, perf.get_cold_ttff_ms()),
            (
                VERIFY_METRIC_LABEL_LONG_SCROLL_P95,
                perf.get_long_scroll_latency_p95_ms(),
            ),
            (VERIFY_METRIC_LABEL_SOAK_P95, perf.get_soak_latency_p95_ms()),
            (
                VERIFY_METRIC_LABEL_FS_OPEN_P95,
                perf.get_fullscreen_open_p95_ms(),
            ),
        ] {
            match val.as_measured() {
                Some(&num) if num <= 0.0 || !num.is_finite() => {
                    errs.push(format!("{label} must be finite > 0.0, got {num}"));
                }
                None if report.get_verdict() == VerifyVerdict::Pass => {
                    errs.push(format!("{label} cannot be unobservable on pass verdict"));
                }
                _ => {}
            }
        }
        if perf.get_idle_rss_bytes().as_measured() == Some(&0) {
            errs.push(VERIFY_ERR_IDLE_RSS_ZERO.to_string());
        }
        if report.get_verdict() == VerifyVerdict::Pass {
            if !perf.get_soak_frames_completed().is_measured() {
                errs.push(VERIFY_ERR_SOAK_FRAMES_UNOBS.to_string());
            }
            match perf.get_soak_live_node_drift().as_measured() {
                None => errs.push(VERIFY_ERR_SOAK_DRIFT_UNOBS.to_string()),
                Some(&drift) if drift > 0 => errs.push(VERIFY_ERR_SOAK_DRIFT_NONZERO.to_string()),
                Some(_) => {}
            }
            if let Some(&fs_redraws) = perf.get_fullscreen_idle_redraw_count().as_measured()
                && fs_redraws > 0
            {
                errs.push(VERIFY_ERR_FS_IDLE_REDRAWS_NONZERO.to_string());
            }
            if let Some(&fs_blurs) = perf.get_fullscreen_full_viewport_blur_count().as_measured()
                && fs_blurs > 0
            {
                errs.push(VERIFY_ERR_FS_BLUR_COUNT_NONZERO.to_string());
            }
        }
    }
    if suites.get_visual_quality().get_status() != VerifySuiteStatus::Skipped
        && filter != VerifySuiteFilter::ThreeD
        && mode == VerifyExecutionMode::HeadlessCpu
        && report.get_verdict() == VerifyVerdict::Pass
        && !suites
            .get_visual_quality()
            .get_stale_ghost_pixel_count()
            .is_measured()
    {
        errs.push(VERIFY_ERR_GHOST_UNOBS.to_string());
    }
    if let Some(base_doc) = baseline {
        let base_fails: Vec<VerifyFailure> = evaluate_against_baseline(report, base_doc);
        if report.get_verdict() == VerifyVerdict::Pass && !base_fails.is_empty() {
            for item in base_fails.iter() {
                errs.push(format!(
                    "baseline violation on pass verdict: {} expected {} actual {}",
                    item.get_rule_id(),
                    item.get_expected(),
                    item.get_actual()
                ));
            }
        }
    }
    if report.get_verdict() == VerifyVerdict::Pass {
        let has_err_failure: bool = report
            .get_failures()
            .iter()
            .any(|item: &VerifyFailure| item.get_severity() == VerifySeverity::Error);
        if has_err_failure {
            errs.push("verdict cannot be pass while error failures are present".to_string());
        }
    }
    errs
}

/// Resets probe-owned reactive state unless a live single-threaded caller must be preserved.
#[cfg(target_arch = "wasm32")]
fn reset_verify_reactive_runtime() {
    let preserve: bool = VERIFY_PRESERVE_REACTIVE_RUNTIME
        .try_with(Cell::get)
        .unwrap_or(false);
    if !preserve {
        ReactiveRuntime::reset();
    }
}

/// Resets probe-owned reactive state on targets that support isolated worker threads.
#[cfg(not(target_arch = "wasm32"))]
fn reset_verify_reactive_runtime() {
    ReactiveRuntime::reset();
}

/// Computes the non-negative allocation delta between two cumulative counter samples.
///
/// # Arguments
///
/// - `Option<u64>` - Previous cumulative allocation count, or `None` for the first sample.
/// - `u64` - Current cumulative allocation count.
///
/// # Returns
///
/// - `u64` - Allocations observed since the previous sample.
#[must_use]
pub(crate) fn steady_state_alloc_delta(previous: Option<u64>, current: u64) -> u64 {
    previous.map_or(0, |previous_count: u64| {
        current.saturating_sub(previous_count)
    })
}

/// Computes a per-frame allocation delta and the next cumulative sample.
///
/// # Arguments
///
/// - `Option<(u64, u64)>` - Previous frame identifier and cumulative allocation count.
/// - `u64` - Current frame identifier.
/// - `u64` - Current cumulative allocation count.
///
/// # Returns
///
/// - `(u64, Option<(u64, u64)>)` - Frame allocation delta and next sample state.
#[must_use]
pub(crate) fn steady_state_alloc_frame_delta(
    previous: Option<(u64, u64)>,
    frame_id: u64,
    current: u64,
) -> (u64, Option<(u64, u64)>) {
    match previous {
        Some((previous_frame, _previous_count)) if previous_frame == frame_id => (0, previous),
        Some((_previous_frame, previous_count)) => (
            steady_state_alloc_delta(Some(previous_count), current),
            Some((frame_id, current)),
        ),
        None => (0, Some((frame_id, current))),
    }
}

/// Samples live allocation telemetry as a per-frame delta.
///
/// # Arguments
///
/// - `u64` - Current live frame identifier.
///
/// # Returns
///
/// - `u64` - Allocation delta for this frame, or zero for repeated samples of one frame.
#[must_use]
fn sample_steady_state_allocs(frame_id: u64) -> u64 {
    let current: u64 = VERIFY_ALLOC_COUNT.load(Ordering::Acquire);
    let previous: Option<(u64, u64)> = VERIFY_PREVIOUS_ALLOC_SAMPLE
        .try_with(|sample: &Cell<Option<(u64, u64)>>| sample.get())
        .unwrap_or(None);
    let (delta, next): (u64, Option<(u64, u64)>) =
        steady_state_alloc_frame_delta(previous, frame_id, current);
    if next != previous {
        let _: Result<(), _> = VERIFY_PREVIOUS_ALLOC_SAMPLE
            .try_with(|sample: &Cell<Option<(u64, u64)>>| sample.set(next));
    }
    delta
}

/// Parses shared live/headless verification options from a protocol request.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON protocol request.
///
/// # Returns
///
/// - `VerifyRunConfig` - Normalized suite, commit, viewport, and fail-fast configuration.
#[cfg(any(test, debug_assertions, feature = "devtools"))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn verify_run_config_from_request(request: &Value) -> VerifyRunConfig {
    let mut config: VerifyRunConfig = VerifyRunConfig::default();
    let suite: VerifySuiteFilter = request
        .get(VERIFY_SUITE_ARG_KEY)
        .and_then(Value::as_str)
        .and_then(VerifySuiteFilter::parse_filter)
        .unwrap_or(VerifySuiteFilter::All);
    let _: &mut VerifyRunConfig = config.set_suite_filter(suite);
    if let Some(commit) = request.get(VERIFY_COMMIT_ARG_KEY).and_then(Value::as_str) {
        let _: &mut VerifyRunConfig = config.set_commit_sha(commit.to_string());
    }
    if let Some(fail_fast) = request.get(VERIFY_FAIL_FAST_KEY).and_then(Value::as_bool) {
        let _: &mut VerifyRunConfig = config.set_fail_fast(fail_fast);
    }
    if let Some(viewports) = request
        .get(VERIFY_VIEWPORTS_ARG_KEY)
        .and_then(Value::as_bool)
    {
        let _: &mut VerifyRunConfig = config.set_multi_viewport(viewports);
    }
    config
}

/// Verifies dynamic UI sandbox policy enforcement, observability telemetry capture, and clean native layout mounting.
///
/// # Arguments
///
/// - `&mut Vec<VerifyFailure>` - Failure collector updated when sandbox or layout invariants fail.
///
/// # Returns
///
/// - `bool` - `true` when all dynamic UI security and layout checks passed.
fn probe_dynamic_ui_observability(failures: &mut Vec<VerifyFailure>) -> bool {
    AiDynamicSpec::reset_telemetry();
    let empty_state: BTreeMap<String, Value> = BTreeMap::new();
    let empty_ev: BTreeMap<String, Value> = BTreeMap::new();
    let strict_denied: bool = AiDynamicScriptVm::execute_with_policy(
        VERIFY_DYNAMIC_PROBE_SCRIPT,
        &empty_state,
        &empty_ev,
        (320.0, 200.0),
        AiDynamicSandboxPolicy::strict(),
    )
    .is_err();
    let default_ok: bool = AiDynamicScriptVm::execute_with_policy(
        VERIFY_DYNAMIC_PROBE_SCRIPT,
        &empty_state,
        &empty_ev,
        (320.0, 200.0),
        AiDynamicSandboxPolicy::default(),
    )
    .is_ok();
    let snap: AiDynamicTelemetrySnapshot = AiDynamicSpec::telemetry_snapshot();
    let telemetry_ok: bool = strict_denied
        && default_ok
        && snap.get_policy_denials() >= 1
        && snap.get_total_executions() >= 1;
    let parsed_opt: Option<AiDynamicSpec> = AiDynamicSpec::parse(VERIFY_DYNAMIC_PROBE_SPEC).ok();
    let layout_errors: usize = if let Some(spec) = parsed_opt {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(720, 480).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
        if let Ok(mut app) = App::new(cfg) {
            let _: NodeId = app.mount(move || {
                EuvAiDynamicUi::from_spec(spec.clone(), tokens)
                    .show_telemetry_hud(true)
                    .render()
            });
            let _: Option<FrameStats> = app.step_frame().ok();
            let audit: UiAnomalyReport =
                UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
            audit.get_error_count()
        } else {
            1
        }
    } else {
        1
    };
    if !telemetry_ok || layout_errors > 0 {
        failures.push(VerifyFailure::new(
            VERIFY_SUITE_KEY_UI.to_string(),
            VERIFY_RULE_DYNAMIC_UI_SANDBOX.to_string(),
            VerifySeverity::Error,
            VERIFY_EXPECTED_DYNAMIC_PASS.to_string(),
            format!("telemetry_ok={telemetry_ok},layout_errors={layout_errors}"),
            VERIFY_ROUTE_DYNAMIC_UI.to_string(),
            None,
        ));
        return false;
    }
    true
}

/// Runs the full deterministic in-process `EuvVerifyProtocol v1` headless probe suite.
///
/// # Arguments
///
/// - `&VerifyRunConfig` - Suite filter, commit SHA, fail-fast toggle, and optional baseline.
///
/// # Returns
///
/// - `VerifyProtocolReportV1` - Complete machine-verifiable JSON protocol report.
#[must_use]
pub(crate) fn run_headless_verify_protocol(config: &VerifyRunConfig) -> VerifyProtocolReportV1 {
    let _run_guard: VerifyRunLockGuard = VerifyRunLockGuard::acquire();
    PanicForensicsRecord::install_hook();
    let started: MonotonicInstant = MonotonicInstant::now();
    let filter: VerifySuiteFilter = config.get_suite_filter();
    let fail_fast: bool = config.get_fail_fast();
    let multi_viewport: bool = config.get_multi_viewport();
    let only_3d: bool = filter == VerifySuiteFilter::ThreeD;
    let mut failures: Vec<VerifyFailure> = Vec::new();
    let mut cached_wcag_floor: Option<f64> = None;
    let mut aborted: bool = false;
    let mut ui_report: UiConsistencySuiteReport = if filter.includes_ui() {
        let (rep, wcag): (UiConsistencySuiteReport, f64) =
            probe_ui_consistency_suite(multi_viewport, &mut failures);
        cached_wcag_floor = Some(wcag);
        if rep.get_status() == VerifySuiteStatus::Fail && fail_fast {
            aborted = true;
        }
        rep
    } else {
        UiConsistencySuiteReport::default()
    };
    if !aborted && filter.includes_dynamic_ui() && !probe_dynamic_ui_observability(&mut failures) {
        let _: &mut UiConsistencySuiteReport = ui_report.set_status(VerifySuiteStatus::Fail);
        if fail_fast {
            aborted = true;
        }
    }
    let interaction_report: InteractionLogicSuiteReport =
        if !aborted && filter.includes_interaction() {
            let rep: InteractionLogicSuiteReport =
                probe_interaction_logic_suite(only_3d, &mut failures);
            if rep.get_status() == VerifySuiteStatus::Fail && fail_fast {
                aborted = true;
            }
            rep
        } else {
            InteractionLogicSuiteReport::default()
        };
    let perf_report: PerfNonRegressionSuiteReport = if !aborted && filter.includes_perf() {
        let rep: PerfNonRegressionSuiteReport = probe_perf_non_regression_suite(&mut failures);
        if rep.get_status() == VerifySuiteStatus::Fail && fail_fast {
            aborted = true;
        }
        rep
    } else {
        PerfNonRegressionSuiteReport::default()
    };
    let visual_report: VisualQualitySuiteReport = if !aborted && filter.includes_visual() {
        probe_visual_quality_suite(only_3d, cached_wcag_floor, &mut failures)
    } else {
        VisualQualitySuiteReport::default()
    };
    let any_failed: bool = ui_report.get_status() == VerifySuiteStatus::Fail
        || interaction_report.get_status() == VerifySuiteStatus::Fail
        || perf_report.get_status() == VerifySuiteStatus::Fail
        || visual_report.get_status() == VerifySuiteStatus::Fail
        || !failures.is_empty();
    let verdict: VerifyVerdict = if any_failed {
        VerifyVerdict::Fail
    } else {
        VerifyVerdict::Pass
    };
    let elapsed_ms: u64 = elapsed_ms_since(started);
    let commit_sha: String = if config.get_commit_sha().trim().is_empty() {
        VERIFY_DEFAULT_COMMIT.to_string()
    } else {
        config.get_commit_sha().clone()
    };
    let mut report: VerifyProtocolReportV1 = VerifyProtocolReportV1 {
        schema_version: VERIFY_PROTOCOL_SCHEMA_V1.to_string(),
        verifier_version: VERIFY_PROTOCOL_VERIFIER_VERSION.to_string(),
        commit_sha,
        platform: host_platform_tag(),
        execution_mode: VerifyExecutionMode::HeadlessCpu,
        suite_filter: filter,
        timestamp_utc: PanicForensicsRecord::format_utc_timestamp_now(),
        elapsed_ms,
        verdict,
        suites: VerifySuitesReport::new(ui_report, interaction_report, perf_report, visual_report),
        failures,
    };
    if let Some(baseline) = config.baseline_value() {
        apply_baseline_evaluation(&mut report, baseline);
    }
    report
}

/// Encodes packed RGBA8 pixels into a binary PPM (`P6`) byte vector and writes it to `out_path`.
///
/// # Arguments
///
/// - `&[u8]` - Packed RGBA8 pixel bytes (`width * height * 4`).
/// - `u32` - Physical width in pixels.
/// - `u32` - Physical height in pixels.
/// - `&Path` - Destination filesystem path.
///
/// # Returns
///
/// - `Option<String>` - Written file path string on success, or `None` when empty or write fails.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn write_rgba_as_ppm(pixels: &[u8], width: u32, height: u32, out_path: &Path) -> Option<String> {
    if width == 0 || height == 0 || pixels.len() < (width as usize) * (height as usize) * 4 {
        return None;
    }
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
        && fs::create_dir_all(parent).is_err()
    {
        return None;
    }
    let header: String = format!("P6\n{width} {height}\n255\n");
    let mut buf: Vec<u8> =
        Vec::with_capacity(header.len() + (width as usize) * (height as usize) * 3);
    buf.extend_from_slice(header.as_bytes());
    for px in pixels.as_chunks::<4>().0 {
        buf.push(px[0]);
        buf.push(px[1]);
        buf.push(px[2]);
    }
    fs::write(out_path, buf)
        .ok()
        .map(|_: ()| out_path.display().to_string())
}

/// Saves a fail-only raw PPM framebuffer diagnostic artifact when a verification check fails.
///
/// # Arguments
///
/// - `&Framebuffer` - Failing framebuffer snapshot.
/// - `u64` - Frame identifier used in filename.
///
/// # Returns
///
/// - `Option<String>` - Written file path on native targets, or `None` when unavailable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn write_fail_only_diagnostic_ppm(fb: &Framebuffer, frame_id: u64) -> Option<String> {
    let out_path: PathBuf = temp_dir().join(format!(
        "{VERIFY_DIAG_FAIL_PNG_PREFIX}-f{frame_id}.{VERIFY_PNG_EXT}"
    ));
    write_rgba_as_ppm(
        fb.get_pixels().as_slice(),
        fb.get_width(),
        fb.get_height(),
        &out_path,
    )
}

/// Saves a redacted binary PPM diagnostic screenshot from `app`'s active framebuffer to `explicit_path` or a temp path.
///
/// # Arguments
///
/// - `&App` - Live application runtime.
/// - `Option<&Path>` - Optional explicit output path; defaults to system temp directory.
///
/// # Returns
///
/// - `Option<String>` - Written file path string on success, or `None` when no framebuffer exists.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn write_redacted_diagnostic_ppm(
    app: &App,
    explicit_path: Option<&Path>,
) -> Option<String> {
    let (pixels, width, height, _masked): (Vec<u8>, u32, u32, Vec<AiRedactedRegion>) =
        AiSchemaProtocol::capture_redacted_rgba(app)?;
    let fallback: PathBuf = temp_dir().join(format!(
        "{VERIFY_DIAG_FAIL_PNG_PREFIX}-f{}.{VERIFY_PNG_EXT}",
        app.get_renderer().get_frame_index()
    ));
    let target: &Path = explicit_path.unwrap_or(&fallback);
    write_rgba_as_ppm(pixels.as_slice(), width, height, target)
}

/// Builds a truthful failure report when the isolated headless worker cannot run.
///
/// # Arguments
///
/// - `&VerifyRunConfig` - Requested verification configuration.
///
/// # Returns
///
/// - `VerifyProtocolReportV1` - Failed report preserving the requested suite and commit.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
fn isolated_worker_failure_report(config: &VerifyRunConfig) -> VerifyProtocolReportV1 {
    let failure: VerifyFailure = VerifyFailure::new(
        VERIFY_SUITE_KEY_UI.to_string(),
        VERIFY_RULE_ISOLATED_WORKER.to_string(),
        VerifySeverity::Error,
        VERIFY_REASON_ISOLATED_WORKER.to_string(),
        VERIFY_REASON_ISOLATED_WORKER.to_string(),
        config.get_commit_sha().clone(),
        None,
    );
    let mut report: VerifyProtocolReportV1 = VerifyProtocolReportV1 {
        schema_version: VERIFY_PROTOCOL_SCHEMA_V1.to_string(),
        verifier_version: VERIFY_PROTOCOL_VERIFIER_VERSION.to_string(),
        commit_sha: config.get_commit_sha().clone(),
        platform: host_platform_tag(),
        execution_mode: VerifyExecutionMode::HeadlessCpu,
        suite_filter: config.get_suite_filter(),
        timestamp_utc: PanicForensicsRecord::format_utc_timestamp_now(),
        elapsed_ms: 0,
        verdict: VerifyVerdict::Fail,
        suites: VerifySuitesReport::default(),
        failures: vec![failure],
    };
    if let Some(baseline) = config.baseline_value() {
        apply_baseline_evaluation(&mut report, baseline);
    }
    report
}

/// Replaces headless anomaly totals with the live app's authoritative audit totals.
///
/// # Arguments
///
/// - `&mut UiConsistencySuiteReport` - Live UI suite report to update.
/// - `u64` - Live anomaly error count.
/// - `u64` - Live anomaly warning count.
pub(crate) fn apply_live_ui_anomaly_counts(
    ui: &mut UiConsistencySuiteReport,
    live_errors: u64,
    live_warnings: u64,
) {
    let _: &mut UiConsistencySuiteReport = ui
        .set_anomaly_error_count(MeasuredValue::measured(live_errors))
        .set_anomaly_warning_count(MeasuredValue::measured(live_warnings));
}

/// Runs `EuvVerifyProtocol v1` directly against a live `App` inside a running native/simulator/Web host, saving screenshots ONLY on failure.
///
/// # Arguments
///
/// - `&mut App` - Live application runtime.
/// - `VerifySuiteFilter` - Requested suite filter.
/// - `Option<&AiAppHooks>` - Optional host application hooks for route metadata.
///
/// # Returns
///
/// - `VerifyProtocolReportV1` - Live protocol report (`execution_mode = "live_bridge"`).
#[must_use]
pub(crate) fn run_live_verify_protocol(
    app: &mut App,
    suite_filter: VerifySuiteFilter,
    hooks: Option<&AiAppHooks>,
) -> VerifyProtocolReportV1 {
    let mut config: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = config.set_suite_filter(suite_filter);
    run_live_verify_protocol_with_config(app, &config, hooks)
}

/// Runs live verification with shared CLI/protocol options while isolating headless probes.
///
/// # Arguments
///
/// - `&mut App` - Live application runtime.
/// - `&VerifyRunConfig` - Suite, commit, viewport, and fail-fast options.
/// - `Option<&AiAppHooks>` - Optional host application hooks for route metadata.
///
/// # Returns
///
/// - `VerifyProtocolReportV1` - Live protocol report (`execution_mode = "live_bridge"`).
#[must_use]
pub(crate) fn run_live_verify_protocol_with_config(
    app: &mut App,
    config: &VerifyRunConfig,
    hooks: Option<&AiAppHooks>,
) -> VerifyProtocolReportV1 {
    let started: MonotonicInstant = MonotonicInstant::now();
    let suite_filter: VerifySuiteFilter = config.get_suite_filter();
    let active_route: String = hooks
        .and_then(|hook_ref: &AiAppHooks| hook_ref.read_route())
        .unwrap_or_else(|| {
            PanicForensicsRecord::snapshot_runtime_context()
                .get_active_route()
                .clone()
        });
    let mut audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = audit_cfg
        .set_check_orphan_input_action_button(true)
        .set_check_interior_blank_void(true);
    let anomaly_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(app, &audit_cfg);
    let live_orphan_buttons: u64 = anomaly_report
        .findings_for_rule(UiAnomalyRule::OrphanInputActionButton)
        .len() as u64;
    let live_interior_voids: u64 = anomaly_report
        .findings_for_rule(UiAnomalyRule::InteriorBlankVoid)
        .len() as u64;
    let live_ghost_diff: Option<GhostPixelDiffReport> = if suite_filter.includes_visual()
        && suite_filter != VerifySuiteFilter::ThreeD
        && app.get_renderer().framebuffer().is_some()
    {
        UiAnomalyAuditor::audit_framebuffer_ghost_pixels(
            app,
            ANOMALY_DEFAULT_GHOST_CHANNEL_TOLERANCE,
        )
        .ok()
    } else {
        None
    };
    #[cfg(not(target_arch = "wasm32"))]
    let mut report: VerifyProtocolReportV1 = {
        let worker_config: VerifyRunConfig = config.clone();
        let worker_name: String = VERIFY_ISOLATED_WORKER_NAME.to_string();
        match Builder::new()
            .name(worker_name)
            .spawn(move || run_headless_verify_protocol(&worker_config))
        {
            Ok(worker) => match worker.join() {
                Ok(worker_report) => worker_report,
                Err(_payload) => isolated_worker_failure_report(config),
            },
            Err(_error) => isolated_worker_failure_report(config),
        }
    };
    #[cfg(target_arch = "wasm32")]
    let mut report: VerifyProtocolReportV1 = {
        let _preserve_guard: VerifyReactivePreserveGuard = VerifyReactivePreserveGuard::enter();
        run_headless_verify_protocol(config)
    };
    let _: &mut VerifyProtocolReportV1 = report.set_execution_mode(VerifyExecutionMode::LiveBridge);
    let live_errors: u64 = anomaly_report.get_error_count() as u64;
    let live_warnings: u64 = anomaly_report.get_warning_count() as u64;
    if suite_filter.includes_ui() {
        let ui: &mut UiConsistencySuiteReport = report.get_mut_suites().get_mut_ui_consistency();
        apply_live_ui_anomaly_counts(ui, live_errors, live_warnings);
        let _: &mut UiConsistencySuiteReport = ui
            .set_orphan_input_button_violations(MeasuredValue::measured(live_orphan_buttons))
            .set_interior_blank_void_count(MeasuredValue::measured(live_interior_voids));
        if live_errors > 0 {
            let _: &mut UiConsistencySuiteReport = ui.set_status(VerifySuiteStatus::Fail);
            #[cfg(not(target_arch = "wasm32"))]
            let artifact: Option<String> =
                app.get_renderer()
                    .framebuffer()
                    .and_then(|fb: &Framebuffer| {
                        write_fail_only_diagnostic_ppm(fb, anomaly_report.get_frame_id())
                    });
            #[cfg(target_arch = "wasm32")]
            let artifact: Option<String> = None;
            report.get_mut_failures().push(VerifyFailure::new(
                VERIFY_SUITE_KEY_UI.to_string(),
                VERIFY_RULE_UI_ANOMALY_ERROR.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO.to_string(),
                live_errors.to_string(),
                active_route.clone(),
                artifact,
            ));
            let _: &mut VerifyProtocolReportV1 = report.set_verdict(VerifyVerdict::Fail);
        }
    }
    if suite_filter.includes_perf() {
        let cpu_metric: MeasuredValue<f64> = hooks
            .and_then(AiAppHooks::read_idle_cpu_percent)
            .filter(|val: &f64| val.is_finite() && *val >= 0.0)
            .map(MeasuredValue::measured)
            .unwrap_or_else(|| MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_CPU_SAMPLER));
        let rss_metric: MeasuredValue<u64> = hooks
            .and_then(AiAppHooks::read_idle_rss_bytes)
            .filter(|val: &u64| *val > 0)
            .map(MeasuredValue::measured)
            .unwrap_or_else(|| MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_RSS_SAMPLER));
        let tol: VerifyBaselineTolerances = config
            .baseline_value()
            .map(VerifyBaselineV1::get_tolerances)
            .unwrap_or_default();
        let mut live_perf_failures: Vec<VerifyFailure> = Vec::new();
        let perf: &mut PerfNonRegressionSuiteReport =
            report.get_mut_suites().get_mut_perf_non_regression();
        let _: &mut PerfNonRegressionSuiteReport = perf
            .set_idle_cpu_percent(cpu_metric)
            .set_idle_rss_bytes(rss_metric);
        if append_perf_idle_resource_failures(perf, tol, &mut live_perf_failures) {
            let _: &mut PerfNonRegressionSuiteReport = perf.set_status(VerifySuiteStatus::Fail);
            report.get_mut_failures().extend(live_perf_failures);
            let _: &mut VerifyProtocolReportV1 = report.set_verdict(VerifyVerdict::Fail);
        }
    }
    if suite_filter.includes_visual() {
        let ghost_metric: MeasuredValue<u64> = if suite_filter == VerifySuiteFilter::ThreeD {
            MeasuredValue::unobservable(VERIFY_REASON_NOT_IN_3D_SUITE)
        } else if let Some(ref diff_rep) = live_ghost_diff {
            MeasuredValue::measured(diff_rep.get_total_mismatched_pixels() as u64)
        } else {
            MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_FRAMEBUFFER)
        };
        let ghost_failed_px: u64 = ghost_metric.as_measured().copied().unwrap_or(0);
        let vis: &mut VisualQualitySuiteReport = report.get_mut_suites().get_mut_visual_quality();
        let _: &mut VisualQualitySuiteReport = vis
            .set_gpu_validation_errors(MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_GPU_ERR))
            .set_console_errors(MeasuredValue::unobservable(
                VERIFY_REASON_LIVE_NO_CONSOLE_ERR,
            ))
            .set_stale_ghost_pixel_count(ghost_metric);
        if ghost_failed_px > 0 {
            let _: &mut VisualQualitySuiteReport = vis.set_status(VerifySuiteStatus::Fail);
            #[cfg(not(target_arch = "wasm32"))]
            let artifact: Option<String> = write_redacted_diagnostic_ppm(app, None);
            #[cfg(target_arch = "wasm32")]
            let artifact: Option<String> = None;
            report.get_mut_failures().push(VerifyFailure::new(
                VERIFY_SUITE_KEY_VISUAL.to_string(),
                VERIFY_RULE_VIS_GHOST_PIXELS.to_string(),
                VerifySeverity::Error,
                VERIFY_EXPECTED_ZERO.to_string(),
                ghost_failed_px.to_string(),
                active_route,
                artifact,
            ));
            let _: &mut VerifyProtocolReportV1 = report.set_verdict(VerifyVerdict::Fail);
        }
    }
    let _: &mut VerifyProtocolReportV1 = report.set_elapsed_ms(elapsed_ms_since(started));
    report
}

/// Maps a `NodeKind` reference to its canonical normalized display-snapshot kind label.
///
/// # Arguments
///
/// - `&NodeKind` - Scene node kind reference.
///
/// # Returns
///
/// - `&'static str` - Normalized lowercase node kind string.
#[must_use]
fn display_node_kind_label(kind: &NodeKind) -> &'static str {
    match kind {
        NodeKind::View => VERIFY_NODE_KIND_VIEW,
        NodeKind::Text(_) => VERIFY_NODE_KIND_TEXT,
        NodeKind::Image(_) => VERIFY_NODE_KIND_IMAGE,
        NodeKind::Input(_) => VERIFY_NODE_KIND_INPUT,
        NodeKind::Canvas(_) => VERIFY_NODE_KIND_CANVAS,
        NodeKind::ScrollView => VERIFY_NODE_KIND_SCROLL,
        NodeKind::Portal => VERIFY_NODE_KIND_PORTAL,
        _ => VERIFY_NODE_KIND_OTHER,
    }
}

/// Maps a `SceneNode` to its canonical accessibility role label.
///
/// # Arguments
///
/// - `&SceneNode` - Scene node reference.
///
/// # Returns
///
/// - `&'static str` - Canonical role label.
#[must_use]
fn display_node_role_label(node: &SceneNode) -> &'static str {
    if let Some(a11y) = node.a11y_props_ref() {
        return match a11y.get_role() {
            A11yRole::Group => VERIFY_ROLE_GROUP,
            A11yRole::Window => VERIFY_ROLE_WINDOW,
            A11yRole::Region => VERIFY_ROLE_REGION,
            A11yRole::Navigation => VERIFY_ROLE_NAVIGATION,
            A11yRole::Heading => VERIFY_ROLE_HEADING,
            A11yRole::Text => VERIFY_ROLE_TEXT,
            A11yRole::Button => VERIFY_ROLE_BUTTON,
            A11yRole::TextInput => VERIFY_ROLE_INPUT,
            A11yRole::Checkbox => VERIFY_ROLE_CHECKBOX,
            A11yRole::Switch => VERIFY_ROLE_SWITCH,
            A11yRole::Slider => VERIFY_ROLE_SLIDER,
            A11yRole::Tab => VERIFY_ROLE_TAB,
            A11yRole::TabList => VERIFY_ROLE_TAB_LIST,
            A11yRole::List => VERIFY_ROLE_LIST,
            A11yRole::ListItem => VERIFY_ROLE_LIST_ITEM,
            A11yRole::Dialog => VERIFY_ROLE_PORTAL,
            A11yRole::Alert => VERIFY_ROLE_ALERT,
            A11yRole::ProgressBar => VERIFY_ROLE_PROGRESS_BAR,
            A11yRole::Image => VERIFY_ROLE_IMAGE,
            A11yRole::ScrollView => VERIFY_ROLE_SCROLL,
            A11yRole::Link => VERIFY_ROLE_LINK,
            A11yRole::Menu => VERIFY_ROLE_MENU,
            A11yRole::MenuItem => VERIFY_ROLE_MENU_ITEM,
            A11yRole::Canvas => VERIFY_ROLE_CANVAS,
            other => other.native_role_name(PlatformKind::Web),
        };
    }
    match node.get_kind() {
        NodeKind::Text(_) => VERIFY_ROLE_TEXT,
        NodeKind::Input(_) => VERIFY_ROLE_INPUT,
        NodeKind::Image(_) => VERIFY_ROLE_IMAGE,
        NodeKind::Canvas(_) => VERIFY_ROLE_CANVAS,
        NodeKind::ScrollView => VERIFY_ROLE_SCROLL,
        NodeKind::Portal => VERIFY_ROLE_PORTAL,
        _ => VERIFY_ROLE_GENERIC,
    }
}

/// Resolves ancestor-aware screen bounds, clipping, and opacity for a display node.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `&SceneNode` - Target scene node.
/// - `Rect` - Logical viewport rectangle.
///
/// # Returns
///
/// - `(bool, Option<Rect>, f32)` - Tuple `(visible, clipped_bounds, effective_opacity)`.
#[must_use]
fn display_node_visibility(
    tree: &SceneTree,
    node: &SceneNode,
    viewport: Rect,
) -> (bool, Option<Rect>, f32) {
    let mut chain: Vec<&SceneNode> = Vec::new();
    let mut current: Option<&SceneNode> = Some(node);
    while let Some(current_node) = current {
        chain.push(current_node);
        current = current_node
            .parent_id()
            .and_then(|parent_id: NodeId| tree.get_node(parent_id));
    }
    chain.reverse();
    let ancestor_count: usize = chain.len().saturating_sub(1);
    let mut scroll: Point = Point::new(0.0, 0.0);
    let mut clip: Option<Rect> = Some(viewport);
    let mut ancestor_displayed: bool = true;
    let mut ancestor_opacity: f32 = 1.0;
    for &ancestor in chain.iter().take(ancestor_count) {
        let ancestor_style: &Style = ancestor.style_ref();
        let ancestor_layout: LayoutStyle = ancestor_style.get_layout();
        let ancestor_paint: PaintStyle = ancestor_style.get_paint();
        let is_top_layer: bool = matches!(ancestor.get_kind(), NodeKind::Portal)
            || ancestor_layout.get_position() == Position::Fixed;
        if is_top_layer {
            scroll = Point::new(0.0, 0.0);
            clip = Some(viewport);
        }
        ancestor_displayed &=
            ancestor_layout.get_display() != Display::None && ancestor_paint.get_opacity() > 0.0;
        ancestor_opacity *= ancestor_paint.get_opacity().clamp(0.0, 1.0);
        let ancestor_bounds: Rect = ancestor.get_layout_box().get_bounds();
        let ancestor_screen: Rect = Rect::new(
            ancestor_bounds.get_x() - scroll.get_x(),
            ancestor_bounds.get_y() - scroll.get_y(),
            ancestor_bounds.get_width(),
            ancestor_bounds.get_height(),
        );
        if matches!(
            ancestor_layout.get_overflow(),
            Overflow::Hidden | Overflow::Scroll
        ) {
            clip = clip.and_then(|current_clip: Rect| current_clip.intersect(ancestor_screen));
        }
        let ancestor_scroll: Point = ancestor.get_layout_box().get_scroll_offset();
        scroll = Point::new(
            scroll.get_x() + ancestor_scroll.get_x(),
            scroll.get_y() + ancestor_scroll.get_y(),
        );
    }
    let layout_box: LayoutBox = node.get_layout_box();
    let bounds: Rect = layout_box.get_bounds();
    let screen: Rect = Rect::new(
        bounds.get_x() - scroll.get_x(),
        bounds.get_y() - scroll.get_y(),
        bounds.get_width(),
        bounds.get_height(),
    );
    let style_ref: &Style = node.style_ref();
    let effective_opacity: f32 =
        ancestor_opacity * style_ref.get_paint().get_opacity().clamp(0.0, 1.0);
    let candidate_visible: bool = ancestor_displayed
        && style_ref.get_layout().get_display() != Display::None
        && effective_opacity > 0.0
        && screen.get_width() > 0.0
        && screen.get_height() > 0.0
        && clip.is_some();
    let clipped: Option<Rect> = if candidate_visible {
        clip.and_then(|current_clip: Rect| current_clip.intersect(screen))
    } else {
        None
    };
    let visible: bool = candidate_visible && clipped.is_some();
    (visible, clipped, effective_opacity)
}

/// Captures a complete mathematical `VerifyDisplaySnapshotV1` (`SceneTree` geometry + colors + WCAG contrast + `DisplayList` digest) from a live `App`.
///
/// # Arguments
///
/// - `&App` - Live application runtime.
///
/// # Returns
///
/// - `VerifyDisplaySnapshotV1` - Normalized JSON-serializable display snapshot.
#[must_use]
pub(crate) fn capture_display_snapshot(app: &App) -> VerifyDisplaySnapshotV1 {
    let win: WindowState = app.get_window_state();
    let vw: f32 = win.get_logical_width();
    let vh: f32 = win.get_logical_height();
    let scale: f32 = win.get_scale_factor();
    let frame_id: u64 = app.get_renderer().get_frame_index();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let anomaly: UiAnomalyReport = UiAnomalyAuditor::audit_app(app, &audit_cfg);
    let viewport_rect: Rect = Rect::new(0.0, 0.0, vw, vh);
    let clear_color: Color = app.get_config().get_clear_color();
    let (scene_revision, nodes): (u64, Vec<VerifyDisplayNodeSummary>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out_nodes: Vec<VerifyDisplayNodeSummary> =
                Vec::with_capacity(tree.get_nodes().len());
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                let layout_box: LayoutBox = node.get_layout_box();
                let rect: Rect = layout_box.get_bounds();
                let style_ref: &Style = node.style_ref();
                let (visible, clipped, effective_opacity): (bool, Option<Rect>, f32) =
                    display_node_visibility(tree, node, viewport_rect);
                let node_id: NodeId = NodeId::new(idx as u32, node.get_generation());
                let bg: Color = style_ref
                    .get_paint()
                    .background_color()
                    .unwrap_or(COLOR_TRANSPARENT);
                let fg: Color = style_ref.get_text().get_color();
                let effective_bg: Color =
                    UiAnomalyAuditor::effective_background_color(tree, node_id, clear_color);
                let contrast: f32 = UiAnomalyAuditor::wcag_contrast_ratio(
                    fg.multiply_alpha(effective_opacity),
                    effective_bg,
                );
                let label: String = node
                    .a11y_props_ref()
                    .map(|props: &A11yProps| props.get_label().clone())
                    .filter(|lbl: &String| !lbl.is_empty())
                    .unwrap_or_else(|| match node.get_kind() {
                        NodeKind::Text(text_val) => text_val.chars().take(64).collect(),
                        _ => String::new(),
                    });
                let scroll_off: Point = layout_box.get_scroll_offset();
                out_nodes.push(VerifyDisplayNodeSummary {
                    node_id: idx as u32,
                    kind: display_node_kind_label(node.get_kind()).to_string(),
                    role: display_node_role_label(node).to_string(),
                    label,
                    bounds: AiRect::from_rect(rect),
                    clipped_bounds: clipped.map(AiRect::from_rect),
                    z_index: style_ref.get_layout().get_z_index(),
                    opacity: effective_opacity,
                    bg_rgba: bg.to_rgba_bytes(),
                    fg_rgba: fg.to_rgba_bytes(),
                    wcag_contrast: contrast,
                    scroll_offset_x: scroll_off.get_x(),
                    scroll_offset_y: scroll_off.get_y(),
                    visible,
                });
            }
            (tree.get_revision(), out_nodes)
        },
        (0, Vec::new()),
    );
    let raw_cmds: &[DrawCommand] = app.get_renderer().get_display_list().get_commands();
    let mut display_commands: Vec<VerifyDisplayCommandSummary> = Vec::with_capacity(raw_cmds.len());
    for (idx, cmd) in raw_cmds.iter().enumerate() {
        let (kind_str, bounds_rect, text_preview, blur_radius): (
            &'static str,
            Rect,
            Option<String>,
            f32,
        ) = match cmd {
            DrawCommand::FillRoundedRect { rect, border, .. } => {
                let kind_lbl: &'static str = if border.get_width() > 0.0 {
                    VERIFY_CMD_KIND_STROKE_RECT
                } else {
                    VERIFY_CMD_KIND_FILL_RECT
                };
                (kind_lbl, *rect, None, 0.0)
            }
            DrawCommand::LinearGradientRect { rect, .. }
            | DrawCommand::RadialGradientRect { rect, .. }
            | DrawCommand::ConicGradientRect { rect, .. }
            | DrawCommand::BoxShadow { rect, .. } => (VERIFY_CMD_KIND_FILL_RECT, *rect, None, 0.0),
            DrawCommand::BackdropBlur {
                rect, blur_radius, ..
            } => (VERIFY_CMD_KIND_BLUR, *rect, None, *blur_radius),
            DrawCommand::TextRun { rect, text, .. } => {
                let preview: String = text.chars().take(64).collect();
                (VERIFY_CMD_KIND_TEXT_RUN, *rect, Some(preview), 0.0)
            }
            DrawCommand::Image { rect, .. }
            | DrawCommand::SharedImage { rect, .. }
            | DrawCommand::SpriteRegion { rect, .. }
            | DrawCommand::ExternalSurface { rect, .. } => {
                (VERIFY_CMD_KIND_IMAGE, *rect, None, 0.0)
            }
            DrawCommand::PushClip(rect) => (VERIFY_CMD_KIND_CLIP, *rect, None, 0.0),
            DrawCommand::PushRoundedClip { rect, .. } => (VERIFY_CMD_KIND_CLIP, *rect, None, 0.0),
            _ => (VERIFY_CMD_KIND_OTHER, Rect::default(), None, 0.0),
        };
        display_commands.push(VerifyDisplayCommandSummary::new(
            idx,
            kind_str.to_string(),
            AiRect::from_rect(bounds_rect),
            text_preview,
            blur_radius,
        ));
    }
    VerifyDisplaySnapshotV1 {
        schema_version: VERIFY_DISPLAY_SNAPSHOT_SCHEMA_V1.to_string(),
        frame_id,
        scene_revision,
        viewport_width: vw,
        viewport_height: vh,
        scale_factor: scale,
        node_count: nodes.len(),
        nodes,
        display_command_count: display_commands.len(),
        display_commands,
        anomaly_error_count: anomaly.get_error_count(),
        anomaly_warning_count: anomaly.get_warning_count(),
    }
}

/// Captures the bounded chronological runtime event trace and reactive node summary for `/euv/event-trace`.
///
/// # Arguments
///
/// - `Option<&App>` - Optional live application runtime.
/// - `Option<&str>` - Optional active route override.
///
/// # Returns
///
/// - `VerifyEventTraceV1` - Normalized event trace snapshot.
#[must_use]
pub(crate) fn capture_event_trace(
    app: Option<&App>,
    active_route: Option<&str>,
) -> VerifyEventTraceV1 {
    let ctx: PanicRuntimeContext = PanicForensicsRecord::snapshot_runtime_context();
    let events: Vec<RuntimeEventBreadcrumb> = ctx.get_recent_breadcrumbs().clone();
    let route_str: String = active_route
        .filter(|val: &&str| !val.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| ctx.get_active_route().clone());
    let (frame_seq, is_idle): (u64, bool) = match app {
        Some(live_app) => (
            live_app.get_renderer().get_frame_index(),
            live_app.is_idle(),
        ),
        None => (ctx.get_frame_seq(), ctx.get_is_idle()),
    };
    let rstats: ReactiveStats = ReactiveRuntime::global_stats();
    let reactive_nodes: usize = rstats
        .get_live_signals()
        .saturating_add(rstats.get_live_memos())
        .saturating_add(rstats.get_live_effects());
    VerifyEventTraceV1::new(
        VERIFY_EVENT_TRACE_SCHEMA_V1.to_string(),
        frame_seq,
        route_str,
        is_idle,
        reactive_nodes,
        events.len(),
        events,
    )
}

/// Captures exact live frame phase timings, FPS, allocations, and error counts for `/euv/runtime-telemetry`.
///
/// # Arguments
///
/// - `&App` - Live application runtime.
///
/// # Returns
///
/// - `VerifyRuntimeTelemetryV1` - Normalized runtime telemetry snapshot using `MeasuredValue<T>`.
#[must_use]
pub(crate) fn capture_runtime_telemetry(app: &App) -> VerifyRuntimeTelemetryV1 {
    let telemetry: FrameTelemetry = app.last_frame_telemetry();
    let phases: FramePhaseMetrics = telemetry.get_phases();
    let timing_enabled: bool = app.is_telemetry_enabled();
    let layout_ms: MeasuredValue<f64> = if timing_enabled {
        MeasuredValue::measured((phases.get_layout_us() as f64) / 1_000.0)
    } else {
        MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_TIMING)
    };
    let paint_ms: MeasuredValue<f64> = if timing_enabled {
        MeasuredValue::measured(
            ((phases
                .get_paint_list_us()
                .saturating_add(phases.get_raster_us())) as f64)
                / 1_000.0,
        )
    } else {
        MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_TIMING)
    };
    let gpu_ms: MeasuredValue<f64> = MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_GPU_TIMING);
    let present_ms: MeasuredValue<f64> = if timing_enabled {
        MeasuredValue::measured((phases.get_present_us() as f64) / 1_000.0)
    } else {
        MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_TIMING)
    };
    let is_idle: bool = app.is_idle();
    let present_fps: f64 = f64::from(app.present_fps());
    let live_fps: f64 = if is_idle { 0.0 } else { present_fps };
    let allocs: MeasuredValue<u64> = if is_verify_allocator_installed() {
        MeasuredValue::measured(sample_steady_state_allocs(telemetry.get_frame_id()))
    } else {
        MeasuredValue::unobservable(VERIFY_REASON_NO_ALLOCATOR)
    };
    let rstats: ReactiveStats = ReactiveRuntime::global_stats();
    let (error_boundary_count, tripped_error_boundaries): (usize, usize) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let snaps: Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> =
                    tree.error_boundary_snapshots();
                let tripped: usize = snaps
                    .iter()
                    .filter(
                        |entry: &&(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)| {
                            entry.2.get_state() == ErrorBoundaryState::Tripped
                        },
                    )
                    .count();
                (snaps.len(), tripped)
            },
            (0, 0),
        );
    VerifyRuntimeTelemetryV1 {
        schema_version: VERIFY_RUNTIME_TELEMETRY_SCHEMA_V1.to_string(),
        frame_id: telemetry.get_frame_id(),
        layout_ms,
        paint_ms,
        gpu_ms,
        present_ms,
        live_fps,
        present_fps,
        is_idle,
        steady_state_alloc_count: allocs,
        layout_nodes: telemetry.get_layout_nodes(),
        draw_commands: telemetry.get_draw_commands(),
        pixels_shaded: telemetry.get_pixels_shaded(),
        gpu_validation_errors: MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_GPU_ERR),
        console_errors: MeasuredValue::unobservable(VERIFY_REASON_LIVE_NO_CONSOLE_ERR),
        error_boundary_count,
        tripped_error_boundaries,
        reactive_live_signals: rstats.get_live_signals(),
        reactive_live_effects: rstats.get_live_effects(),
        dirty_area_ratio: telemetry.get_dirty_area_ratio(),
    }
}

/// Captures the structured panic forensics feed for `/euv/panic-forensics`.
///
/// # Returns
///
/// - `VerifyPanicForensicsReportV1` - Normalized panic forensics feed.
#[must_use]
pub(crate) fn capture_panic_forensics_report() -> VerifyPanicForensicsReportV1 {
    let records: Vec<PanicForensicsRecord> = PanicForensicsRecord::all();
    VerifyPanicForensicsReportV1::new(
        VERIFY_PANIC_FORENSICS_SCHEMA_V1.to_string(),
        records.len(),
        records,
    )
}

/// Serializes the canonical error envelope when a protocol operation requires an attached live `App`.
///
/// # Returns
///
/// - `String` - Normalized JSON error payload.
#[cfg(any(test, debug_assertions, feature = "devtools"))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
fn no_live_app_json() -> String {
    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
        VERIFY_ERR_NO_LIVE_APP,
        VERIFY_ERR_MSG_NO_LIVE_APP.to_string(),
    );
    to_string(&resp).unwrap_or_default()
}

/// Transport-agnostic pure-Rust JSON dispatcher serving AI protocol commands across every target platform (macOS, Windows, Linux, Web/WASM, iOS, Android, HarmonyOS, Terminal).
///
/// # Arguments
///
/// - `Option<&mut App>` - Optional attached live `App` runtime.
/// - `Option<&AiAppHooks>` - Optional host application hooks.
/// - `&str` - JSON request string containing `"op"` (`"verify_protocol"`, `"display_snapshot"`, `"event_trace"`, `"runtime_telemetry"`, `"panic_forensics"`, `"dispatch_action"`).
///
/// # Returns
///
/// - `String` - Normalized JSON response payload.
#[cfg(any(test, debug_assertions, feature = "devtools"))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn dispatch_ai_protocol_json(
    app: Option<&mut App>,
    hooks: Option<&AiAppHooks>,
    request_json: &str,
) -> String {
    let Ok(parsed) = from_str::<Value>(request_json) else {
        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
            VERIFY_ERR_INVALID_PROTOCOL_REQ,
            VERIFY_ERR_MSG_INVALID_JSON.to_string(),
        );
        return to_string(&resp).unwrap_or_default();
    };
    let op: &str = parsed
        .get(VERIFY_OP_KEY)
        .and_then(Value::as_str)
        .unwrap_or("");
    match op {
        VERIFY_OP_VERIFY_PROTOCOL => {
            let config: VerifyRunConfig = verify_run_config_from_request(&parsed);
            let report: VerifyProtocolReportV1 = match app {
                Some(live_app) => run_live_verify_protocol_with_config(live_app, &config, hooks),
                None => run_headless_verify_protocol(&config),
            };
            to_string(&report).unwrap_or_default()
        }
        VERIFY_OP_DISPLAY_SNAPSHOT => match app {
            Some(live_app) => {
                let snap: VerifyDisplaySnapshotV1 = capture_display_snapshot(live_app);
                to_string(&snap).unwrap_or_default()
            }
            None => no_live_app_json(),
        },
        VERIFY_OP_EVENT_TRACE => {
            let route_opt: Option<String> =
                hooks.and_then(|hook_ref: &AiAppHooks| hook_ref.read_route());
            let trace: VerifyEventTraceV1 =
                capture_event_trace(app.as_deref(), route_opt.as_deref());
            to_string(&trace).unwrap_or_default()
        }
        VERIFY_OP_RUNTIME_TELEMETRY => match app {
            Some(live_app) => {
                let tele: VerifyRuntimeTelemetryV1 = capture_runtime_telemetry(live_app);
                to_string(&tele).unwrap_or_default()
            }
            None => no_live_app_json(),
        },
        VERIFY_OP_PANIC_FORENSICS => {
            let feed: VerifyPanicForensicsReportV1 = capture_panic_forensics_report();
            to_string(&feed).unwrap_or_default()
        }
        VERIFY_OP_DISPATCH_ACTION => match app {
            Some(live_app) => {
                let Some(action_val) = parsed.get(VERIFY_ACTION_ARG_KEY) else {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        VERIFY_ERR_INVALID_PROTOCOL_REQ,
                        VERIFY_ERR_MSG_MISSING_ACTION.to_string(),
                    );
                    return to_string(&resp).unwrap_or_default();
                };
                match from_value::<AiAction>(action_val.clone()) {
                    Ok(action) => {
                        let resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
                            live_app,
                            AiSchemaRequest::ExecuteAction { action },
                            hooks,
                        );
                        to_string(&resp).unwrap_or_default()
                    }
                    Err(err) => {
                        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                            VERIFY_ERR_INVALID_PROTOCOL_REQ,
                            err.to_string(),
                        );
                        to_string(&resp).unwrap_or_default()
                    }
                }
            }
            None => no_live_app_json(),
        },
        VERIFY_OP_DIAGNOSTICS
        | VERIFY_OP_EXPLAIN_HIT_TEST
        | VERIFY_OP_AUDIT_ANOMALIES
        | VERIFY_OP_CAPTURE_SCREENSHOT
        | VERIFY_OP_COMPACT_SNAPSHOT => match app {
            Some(live_app) => match from_value::<AiSchemaRequest>(parsed.clone()) {
                Ok(req) => {
                    let resp: AiSchemaResponse =
                        AiSchemaProtocol::handle_with_hooks(live_app, req, hooks);
                    to_string(&resp).unwrap_or_default()
                }
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        VERIFY_ERR_INVALID_PROTOCOL_REQ,
                        err.to_string(),
                    );
                    to_string(&resp).unwrap_or_default()
                }
            },
            None => no_live_app_json(),
        },
        VERIFY_OP_SCHEMA_REQUEST => match app {
            Some(live_app) => {
                let Some(req_val) = parsed.get(VERIFY_REQUEST_ARG_KEY) else {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        VERIFY_ERR_INVALID_PROTOCOL_REQ,
                        VERIFY_ERR_MSG_MISSING_REQUEST.to_string(),
                    );
                    return to_string(&resp).unwrap_or_default();
                };
                match from_value::<AiSchemaRequest>(req_val.clone()) {
                    Ok(req) => {
                        let resp: AiSchemaResponse =
                            AiSchemaProtocol::handle_with_hooks(live_app, req, hooks);
                        to_string(&resp).unwrap_or_default()
                    }
                    Err(err) => {
                        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                            VERIFY_ERR_INVALID_PROTOCOL_REQ,
                            err.to_string(),
                        );
                        to_string(&resp).unwrap_or_default()
                    }
                }
            }
            None => no_live_app_json(),
        },
        _ => {
            let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                VERIFY_ERR_UNSUPPORTED_OP,
                format!("{VERIFY_ERR_MSG_UNKNOWN_OP}: {op}"),
            );
            to_string(&resp).unwrap_or_default()
        }
    }
}

/// Convenience wrapper invoking `dispatch_ai_protocol_json` without an attached live `App` (headless / CLI / FFI / WASM).
///
/// # Arguments
///
/// - `&str` - JSON request string.
///
/// # Returns
///
/// - `String` - Normalized JSON response string.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
#[must_use]
pub(crate) fn dispatch_headless_ai_protocol_json(request_json: &str) -> String {
    dispatch_ai_protocol_json(None, None, request_json)
}

/// Unified C-ABI FFI entrypoint for Swift/ObjC (iOS/macOS), Android JNI, and HarmonyOS NAPI hosts; stripped to 0 bytes unless `devtools` is enabled.
///
/// # Arguments
///
/// - `*const c_char` - Pointer to UTF-8 JSON request bytes (null-terminated when `request_len == 0`).
/// - `usize` - Explicit byte length (`0` reads until NUL terminator).
///
/// # Returns
///
/// - `*mut c_char` - Newly allocated NUL-terminated UTF-8 JSON response string to free via `euv_ai_protocol_free_string`.
///
/// # Safety
///
/// Caller must ensure `request_ptr` is either null or points to `request_len` readable bytes (or a valid NUL-terminated C string when `request_len == 0`).
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ai_protocol_dispatch_json(
    request_ptr: *const c_char,
    request_len: usize,
) -> *mut c_char {
    if request_ptr.is_null() {
        return null_mut();
    }
    let req_str: String = if request_len > 0 {
        let slice: &[u8] = unsafe { from_raw_parts(request_ptr.cast::<u8>(), request_len) };
        String::from_utf8_lossy(slice).into_owned()
    } else {
        unsafe { CStr::from_ptr(request_ptr) }
            .to_string_lossy()
            .into_owned()
    };
    let response_json: String = dispatch_headless_ai_protocol_json(&req_str);
    CString::new(response_json)
        .map(CString::into_raw)
        .unwrap_or_else(|_: NulError| null_mut())
}

/// Releases a NUL-terminated JSON response string returned by `euv_ai_protocol_dispatch_json`.
///
/// # Arguments
///
/// - `*mut c_char` - Pointer previously returned by `euv_ai_protocol_dispatch_json`.
///
/// # Safety
///
/// Caller must pass either a null pointer or a pointer returned by `euv_ai_protocol_dispatch_json` that has not yet been freed.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ai_protocol_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _: CString = unsafe { CString::from_raw(ptr) };
    }
}

/// Installs the browser `window.__euvAiProtocol` JS bridge on browser `wasm32` when `devtools` is enabled (no-op on native, `guest-wasm`, or default release builds).
pub(crate) fn install_wasm_ai_protocol_bridge() {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let Some(browser_win) = window() else {
            return;
        };
        let bridge_obj: Object = Object::new();
        let invoke_cb: Closure<dyn Fn(String) -> String> =
            Closure::new(|req_json: String| -> String {
                dispatch_headless_ai_protocol_json(&req_json)
            });
        let verify_cb: Closure<dyn Fn(String) -> String> =
            Closure::new(|suite_name: String| -> String {
                let req: String =
                    format!("{{\"op\":\"verify_protocol\",\"suite\":\"{suite_name}\"}}");
                dispatch_headless_ai_protocol_json(&req)
            });
        let display_cb: Closure<dyn Fn() -> String> = Closure::new(|| -> String {
            dispatch_headless_ai_protocol_json(VERIFY_WASM_REQ_DISPLAY_SNAPSHOT)
        });
        let events_cb: Closure<dyn Fn() -> String> = Closure::new(|| -> String {
            dispatch_headless_ai_protocol_json(VERIFY_WASM_REQ_EVENT_TRACE)
        });
        let telemetry_cb: Closure<dyn Fn() -> String> = Closure::new(|| -> String {
            dispatch_headless_ai_protocol_json(VERIFY_WASM_REQ_RUNTIME_TELEMETRY)
        });
        let panics_cb: Closure<dyn Fn() -> String> = Closure::new(|| -> String {
            dispatch_headless_ai_protocol_json(VERIFY_WASM_REQ_PANIC_FORENSICS)
        });
        let action_cb: Closure<dyn Fn(String) -> String> =
            Closure::new(|req_json: String| -> String {
                let req: String = format!("{{\"op\":\"dispatch_action\",\"action\":{req_json}}}");
                dispatch_headless_ai_protocol_json(&req)
            });
        let diagnostics_cb: Closure<dyn Fn() -> String> = Closure::new(|| -> String {
            dispatch_headless_ai_protocol_json(VERIFY_WASM_REQ_DIAGNOSTICS)
        });
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_INVOKE),
            invoke_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_VERIFY),
            verify_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_DISPLAY),
            display_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_EVENTS),
            events_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_TELEMETRY),
            telemetry_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_PANICS),
            panics_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_ACTION),
            action_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            bridge_obj.as_ref(),
            &JsValue::from_str(VERIFY_WASM_FN_DIAGNOSTICS),
            diagnostics_cb.as_ref(),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            browser_win.as_ref(),
            &JsValue::from_str(VERIFY_WASM_GLOBAL_BRIDGE),
            bridge_obj.as_ref(),
        );
        invoke_cb.forget();
        verify_cb.forget();
        display_cb.forget();
        events_cb.forget();
        telemetry_cb.forget();
        panics_cb.forget();
        action_cb.forget();
        diagnostics_cb.forget();
    }
}
