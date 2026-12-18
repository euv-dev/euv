use super::*;

/// Resolves the active git commit SHA from the working directory, falling back to `"local"`.
///
/// # Returns
///
/// - `String` - Git HEAD SHA or `"local"`.
#[must_use]
fn resolve_git_commit_sha() -> String {
    let output_res: io::Result<Output> = Command::new(VERIFY_GIT_PROGRAM)
        .args([VERIFY_GIT_ARG_REV, VERIFY_GIT_ARG_HEAD])
        .output();
    match output_res {
        Ok(out) if out.status.success() => {
            let trimmed: String = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if trimmed.is_empty() {
                VERIFY_FALLBACK_COMMIT.to_string()
            } else {
                trimmed
            }
        }
        _ => VERIFY_FALLBACK_COMMIT.to_string(),
    }
}

/// Loads and parses a `VerifyBaselineV1` JSON document from `path`.
///
/// # Arguments
///
/// - `&Path` - Path to baseline JSON file.
///
/// # Returns
///
/// - `io::Result<VerifyBaselineV1>` - Parsed baseline document or I/O/parse error.
pub(crate) fn load_verify_baseline(path: &Path) -> io::Result<VerifyBaselineV1> {
    let raw: String = fs::read_to_string(path)?;
    from_str::<VerifyBaselineV1>(&raw).map_err(|err: serde_json::Error| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{VERIFY_ERR_INVALID_BASELINE} ({}): {err}", path.display()),
        )
    })
}

/// Parses an `http://host[:port][/prefix]` base URL for live verification queries.
///
/// # Arguments
///
/// - `&str` - Raw live bridge URL.
///
/// # Returns
///
/// - `io::Result<(String, String)>` - Tuple `(host_port, base_path_prefix)`.
fn parse_verify_http_url(base_url: &str) -> io::Result<(String, String)> {
    parse_http_url_authority(base_url, VERIFY_ERR_INVALID_URL)
}

/// Queries a live `DevAutomationBridge` at `live_url` with viewport and fail-fast disabled.
///
/// # Arguments
///
/// - `&str` - Base HTTP URL of the live bridge.
/// - `VerifySuiteFilter` - Suite filter forwarded in the query string.
///
/// # Returns
///
/// - `io::Result<VerifyProtocolReportV1>` - Parsed live protocol report or transport/parse error.
pub(crate) fn fetch_live_verify_report(
    live_url: &str,
    suite: VerifySuiteFilter,
) -> io::Result<VerifyProtocolReportV1> {
    fetch_live_verify_report_with_flags(live_url, suite, false, false)
}

/// Sends an HTTP/1.1 JSON request to a live `DevAutomationBridge` endpoint and returns the decoded JSON payload.
///
/// # Arguments
///
/// - `&str` - Base HTTP URL of the live bridge.
/// - `&str` - HTTP method (`"GET"` or `"POST"`).
/// - `&str` - Endpoint path and optional query suffix starting with `'/'`.
/// - `Option<&str>` - Optional JSON request body for `POST`.
///
/// # Returns
///
/// - `io::Result<Value>` - Parsed JSON body (checking envelope `ok == false`).
fn send_live_bridge_json(
    live_url: &str,
    method: &str,
    suffix: &str,
    body: Option<&str>,
) -> io::Result<Value> {
    let (host_port, prefix): (String, String) = parse_verify_http_url(live_url)?;
    let path: String = format!("{prefix}{suffix}");
    let mut stream: TcpStream = TcpStream::connect(&host_port)?;
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let req: String = match body {
        Some(payload) => format!(
            "{method} {path} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
            payload.len()
        ),
        None => {
            format!("{method} {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n")
        }
    };
    stream.write_all(req.as_bytes())?;
    stream.flush()?;
    let mut raw: Vec<u8> = Vec::new();
    let _: usize = stream.read_to_end(&mut raw)?;
    let split_pos: usize = raw
        .windows(VERIFY_HTTP_HDR_SEP.len())
        .position(|window: &[u8]| window == VERIFY_HTTP_HDR_SEP)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, VERIFY_ERR_MALFORMED_HTTP))?;
    let body_bytes: &[u8] = &raw[split_pos + VERIFY_HTTP_HDR_SEP.len()..];
    let body_str: String = String::from_utf8_lossy(body_bytes).trim().to_string();
    let root_val: Value = from_str::<Value>(&body_str).map_err(|err: serde_json::Error| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{VERIFY_ERR_MALFORMED_HTTP}: {err}"),
        )
    })?;
    if root_val.get(VERIFY_JSON_KEY_OK).and_then(Value::as_bool) == Some(false) {
        let msg: &str = root_val
            .get(VERIFY_JSON_KEY_ERROR)
            .and_then(Value::as_str)
            .unwrap_or(VERIFY_ERR_BRIDGE_FAILED);
        return Err(Error::other(msg.to_string()));
    }
    Ok(root_val)
}

/// Writes `content` to `out_path`, creating missing parent directories first.
///
/// # Arguments
///
/// - `&Path` - Destination output file path.
/// - `&str` - UTF-8 payload to write.
///
/// # Returns
///
/// - `io::Result<()>` - Success or filesystem error.
fn write_verify_json_out(out_path: &Path, content: &str) -> io::Result<()> {
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path, content)
}

/// Queries a live `DevAutomationBridge` with explicit viewport and fail-fast flags.
///
/// # Arguments
///
/// - `&str` - Base HTTP URL of the live bridge.
/// - `VerifySuiteFilter` - Suite filter forwarded in the query string.
/// - `bool` - Whether the bridge should sweep all canonical responsive viewports.
/// - `bool` - Whether the bridge should stop after the first failed suite.
///
/// # Returns
///
/// - `io::Result<VerifyProtocolReportV1>` - Parsed live protocol report or transport/parse error.
pub(crate) fn fetch_live_verify_report_with_flags(
    live_url: &str,
    suite: VerifySuiteFilter,
    viewports: bool,
    fail_fast: bool,
) -> io::Result<VerifyProtocolReportV1> {
    let viewports_value: &str = if viewports {
        VERIFY_HTTP_QUERY_TRUE
    } else {
        VERIFY_HTTP_QUERY_FALSE
    };
    let fail_fast_value: &str = if fail_fast {
        VERIFY_HTTP_QUERY_TRUE
    } else {
        VERIFY_HTTP_QUERY_FALSE
    };
    let suffix: String = format!(
        "{VERIFY_HTTP_PATH}?{VERIFY_HTTP_QUERY_SUITE}={}&{VERIFY_HTTP_QUERY_VIEWPORTS}={viewports_value}&{VERIFY_HTTP_QUERY_FAIL_FAST}={fail_fast_value}",
        suite.as_str()
    );
    let root_val: Value = send_live_bridge_json(live_url, VERIFY_HTTP_METHOD_GET, &suffix, None)?;
    let payload_val: Value = match root_val.get(VERIFY_JSON_KEY_DATA) {
        Some(inner) => inner.clone(),
        None => root_val,
    };
    serde_json::from_value::<VerifyProtocolReportV1>(payload_val).map_err(
        |err: serde_json::Error| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{VERIFY_ERR_INVALID_REPORT}: {err}"),
            )
        },
    )
}

/// Formats a `MeasuredValue<u64>` into a concise tabular string.
///
/// # Arguments
///
/// - `&MeasuredValue<u64>` - Measured integer envelope.
///
/// # Returns
///
/// - `String` - Formatted numeric value or `"unobservable"`.
#[must_use]
fn fmt_measured_u64(metric: &MeasuredValue<u64>) -> String {
    match metric.as_measured() {
        Some(val) => val.to_string(),
        None => VERIFY_UNOBS_LABEL.to_string(),
    }
}

/// Formats a `MeasuredValue<f64>` with two decimal places or `"unobservable"`.
///
/// # Arguments
///
/// - `&MeasuredValue<f64>` - Measured floating-point envelope.
///
/// # Returns
///
/// - `String` - Formatted decimal string or `"unobservable"`.
#[must_use]
fn fmt_measured_f64(metric: &MeasuredValue<f64>) -> String {
    match metric.as_measured() {
        Some(val) => format!("{val:.2}"),
        None => VERIFY_UNOBS_LABEL.to_string(),
    }
}

/// Formats a `VerifySuiteStatus` into a concise uppercase badge label.
///
/// # Arguments
///
/// - `VerifySuiteStatus` - Suite execution outcome.
///
/// # Returns
///
/// - `&'static str` - `"PASS"`, `"FAIL"`, or `"SKIP"`.
#[must_use]
const fn suite_status_tag(status: VerifySuiteStatus) -> &'static str {
    match status {
        VerifySuiteStatus::Pass => VERIFY_STATUS_PASS_TAG,
        VerifySuiteStatus::Fail => VERIFY_STATUS_FAIL_TAG,
        VerifySuiteStatus::Skipped => VERIFY_STATUS_SKIP_TAG,
    }
}

/// Formats a `VerifyProtocolReportV1` into a crisp human-readable tabular terminal summary.
///
/// # Arguments
///
/// - `&VerifyProtocolReportV1` - Completed verification report.
///
/// # Returns
///
/// - `String` - Multi-line aligned table summary.
#[must_use]
pub(crate) fn format_verify_report_table(report: &VerifyProtocolReportV1) -> String {
    let verdict_tag: &str = match report.get_verdict() {
        VerifyVerdict::Pass => VERIFY_STATUS_PASS_TAG,
        VerifyVerdict::Fail => VERIFY_STATUS_FAIL_TAG,
    };
    let suites: &VerifySuitesReport = report.get_suites();
    let ui: &UiConsistencySuiteReport = suites.get_ui_consistency();
    let inter: &InteractionLogicSuiteReport = suites.get_interaction_logic();
    let perf: &PerfNonRegressionSuiteReport = suites.get_perf_non_regression();
    let vis: &VisualQualitySuiteReport = suites.get_visual_quality();
    let mut out: String = format!(
        "EuvVerifyProtocol v1 [{verdict_tag}] suite={} platform={} elapsed={}ms\n",
        report.get_suite_filter().as_str(),
        report.get_platform(),
        report.get_elapsed_ms(),
    );
    out.push_str(&format!(
        "  {:<22} {:<6} {:>6}ms  anomalies={} warnings={} themes={} min_wcag={} blur_err={} orphan_btn={} blank_void={}\n",
        VERIFY_ROW_UI,
        suite_status_tag(ui.get_status()),
        ui.get_elapsed_ms(),
        fmt_measured_u64(ui.get_anomaly_error_count()),
        fmt_measured_u64(ui.get_anomaly_warning_count()),
        fmt_measured_u64(ui.get_theme_pairs_checked()),
        fmt_measured_f64(ui.get_min_wcag_contrast_ratio()),
        fmt_measured_u64(ui.get_blur_zorder_violation_count()),
        fmt_measured_u64(ui.get_orphan_input_button_violations()),
        fmt_measured_u64(ui.get_interior_blank_void_count()),
    ));
    out.push_str(&format!(
        "  {:<22} {:<6} {:>6}ms  hover={} scroll={} grab_px={} webview_f0={} portal_rgb={} 3d_boost={} 3d_npc={}\n",
        VERIFY_ROW_INTERACTION,
        suite_status_tag(inter.get_status()),
        inter.get_elapsed_ms(),
        fmt_measured_u64(inter.get_hover_invariance_violations()),
        fmt_measured_u64(inter.get_smooth_scroll_continuity_violations()),
        fmt_measured_f64(inter.get_scrollbar_grab_max_jump_px()),
        fmt_measured_u64(inter.get_webview_frame0_native_dispatches()),
        fmt_measured_f64(inter.get_portal_pointer_move_max_rgb_drift()),
        fmt_measured_u64(inter.get_boost_3d_dropout_count()),
        fmt_measured_u64(inter.get_npc_3d_deadlock_count()),
    ));
    out.push_str(&format!(
        "  {:<22} {:<6} {:>6}ms  p50={}ms p95={}ms p99={}ms ttff={}ms allocs={} idle_fps={}\n",
        VERIFY_ROW_PERF,
        suite_status_tag(perf.get_status()),
        perf.get_elapsed_ms(),
        fmt_measured_f64(perf.get_frame_latency_p50_ms()),
        fmt_measured_f64(perf.get_frame_latency_p95_ms()),
        fmt_measured_f64(perf.get_frame_latency_p99_ms()),
        fmt_measured_f64(perf.get_cold_ttff_ms()),
        fmt_measured_u64(perf.get_steady_state_alloc_count()),
        fmt_measured_f64(perf.get_idle_present_fps()),
    ));
    out.push_str(&format!(
        "  {:<22} {:<6} {:>6}ms  sharpness={} wcag={} flicker_3d={} ssim={} psnr={}dB ghost_px={}\n",
        VERIFY_ROW_VISUAL,
        suite_status_tag(vis.get_status()),
        vis.get_elapsed_ms(),
        fmt_measured_f64(vis.get_hidpi_sharpness_score()),
        fmt_measured_f64(vis.get_wcag_contrast_floor()),
        fmt_measured_f64(vis.get_temporal_3d_flicker_variance()),
        fmt_measured_f64(vis.get_reference_ssim()),
        fmt_measured_f64(vis.get_reference_psnr_db()),
        fmt_measured_u64(vis.get_stale_ghost_pixel_count()),
    ));
    let skipped_suites: usize = [
        ui.get_status(),
        inter.get_status(),
        perf.get_status(),
        vis.get_status(),
    ]
    .iter()
    .filter(|status: &&VerifySuiteStatus| matches!(status, VerifySuiteStatus::Skipped))
    .count();
    let diagnostics: String = format!(
        "  diagnostics: suites=4 failures={} errors={} warnings={} skipped={} commit={} mode={}\n",
        report.get_failures().len(),
        fmt_measured_u64(ui.get_anomaly_error_count()),
        fmt_measured_u64(ui.get_anomaly_warning_count()),
        skipped_suites,
        report.get_commit_sha(),
        match report.get_execution_mode() {
            VerifyExecutionMode::HeadlessCpu => VERIFY_MODE_HEADLESS_CPU,
            VerifyExecutionMode::LiveBridge => VERIFY_MODE_LIVE_BRIDGE,
        },
    );
    out.push_str(&diagnostics);
    if !report.get_failures().is_empty() {
        out.push_str("  failures:\n");
        for failure in report.get_failures().iter() {
            out.push_str(&format!(
                "    - [{}] {} ({}): expected {} got {}\n",
                failure.get_suite(),
                failure.get_rule_id(),
                failure.get_route(),
                failure.get_expected(),
                failure.get_actual(),
            ));
        }
    }
    out
}

/// Loads and parses a previous `VerifyProtocolReportV1` JSON file for cross-round metric comparison.
///
/// # Arguments
///
/// - `&Path` - Path to previous verify report JSON file.
///
/// # Returns
///
/// - `io::Result<VerifyProtocolReportV1>` - Parsed protocol report or I/O/parse error.
pub(crate) fn load_verify_report(path: &Path) -> io::Result<VerifyProtocolReportV1> {
    let raw: String = fs::read_to_string(path)?;
    from_str::<VerifyProtocolReportV1>(&raw).map_err(|err: serde_json::Error| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{VERIFY_ERR_INVALID_COMPARE} ({}): {err}", path.display()),
        )
    })
}

/// Formats an integer `MeasuredValue<u64>` before-vs-after comparison row when both values are measured.
///
/// # Arguments
///
/// - `&str` - Metric identifier label.
/// - `&MeasuredValue<u64>` - Previous-round metric value.
/// - `&MeasuredValue<u64>` - Current-round metric value.
///
/// # Returns
///
/// - `String` - Formatted comparison line.
#[must_use]
fn format_u64_diff_row(
    label: &str,
    prev: &MeasuredValue<u64>,
    curr: &MeasuredValue<u64>,
) -> String {
    match (prev.as_measured(), curr.as_measured()) {
        (Some(&p_val), Some(&c_val)) => {
            let delta: i128 = (c_val as i128) - (p_val as i128);
            format!("    {label:<38} {p_val:>8} -> {c_val:<10} ({delta:+})")
        }
        _ => format!("    {label:<38} {VERIFY_UNOBS_LABEL}"),
    }
}

/// Formats a floating-point `MeasuredValue<f64>` before-vs-after comparison row with percentage delta.
///
/// # Arguments
///
/// - `&str` - Metric identifier label.
/// - `&MeasuredValue<f64>` - Previous-round metric value.
/// - `&MeasuredValue<f64>` - Current-round metric value.
///
/// # Returns
///
/// - `String` - Formatted comparison line.
#[must_use]
fn format_f64_diff_row(
    label: &str,
    prev: &MeasuredValue<f64>,
    curr: &MeasuredValue<f64>,
) -> String {
    match (prev.as_measured(), curr.as_measured()) {
        (Some(&p_val), Some(&c_val)) => {
            let delta: f64 = c_val - p_val;
            let pct: f64 = if p_val.abs() > 1.0e-12 {
                (delta / p_val) * 100.0
            } else {
                0.0
            };
            format!("    {label:<38} {p_val:>8.4} -> {c_val:<10.4} ({delta:+.4}, {pct:+.2}%)")
        }
        _ => format!("    {label:<38} {VERIFY_UNOBS_LABEL}"),
    }
}

/// Formats a concise multi-metric observable diff block comparing `prev` against `curr`.
///
/// # Arguments
///
/// - `&VerifyProtocolReportV1` - Previous-round report.
/// - `&VerifyProtocolReportV1` - Current-round report.
///
/// # Returns
///
/// - `String` - Multi-line observable metric delta summary.
#[must_use]
pub(crate) fn format_verify_comparison_table(
    prev: &VerifyProtocolReportV1,
    curr: &VerifyProtocolReportV1,
) -> String {
    let p_ui: &UiConsistencySuiteReport = prev.get_suites().get_ui_consistency();
    let c_ui: &UiConsistencySuiteReport = curr.get_suites().get_ui_consistency();
    let p_perf: &PerfNonRegressionSuiteReport = prev.get_suites().get_perf_non_regression();
    let c_perf: &PerfNonRegressionSuiteReport = curr.get_suites().get_perf_non_regression();
    let p_vis: &VisualQualitySuiteReport = prev.get_suites().get_visual_quality();
    let c_vis: &VisualQualitySuiteReport = curr.get_suites().get_visual_quality();
    let rows: [String; 16] = [
        format!(
            "  {VERIFY_DIFF_HEADER} {} -> {}",
            prev.get_commit_sha(),
            curr.get_commit_sha()
        ),
        format_u64_diff_row(
            VERIFY_METRIC_UI_ERRORS,
            p_ui.get_anomaly_error_count(),
            c_ui.get_anomaly_error_count(),
        ),
        format_u64_diff_row(
            VERIFY_METRIC_UI_WARNINGS,
            p_ui.get_anomaly_warning_count(),
            c_ui.get_anomaly_warning_count(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_UI_WCAG,
            p_ui.get_min_wcag_contrast_ratio(),
            c_ui.get_min_wcag_contrast_ratio(),
        ),
        format_u64_diff_row(
            VERIFY_METRIC_UI_ORPHAN_BTN,
            p_ui.get_orphan_input_button_violations(),
            c_ui.get_orphan_input_button_violations(),
        ),
        format_u64_diff_row(
            VERIFY_METRIC_UI_INTERIOR_VOID,
            p_ui.get_interior_blank_void_count(),
            c_ui.get_interior_blank_void_count(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_PERF_P50,
            p_perf.get_frame_latency_p50_ms(),
            c_perf.get_frame_latency_p50_ms(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_PERF_P95,
            p_perf.get_frame_latency_p95_ms(),
            c_perf.get_frame_latency_p95_ms(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_PERF_P99,
            p_perf.get_frame_latency_p99_ms(),
            c_perf.get_frame_latency_p99_ms(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_PERF_TTFF,
            p_perf.get_cold_ttff_ms(),
            c_perf.get_cold_ttff_ms(),
        ),
        format_u64_diff_row(
            VERIFY_METRIC_PERF_ALLOCS,
            p_perf.get_steady_state_alloc_count(),
            c_perf.get_steady_state_alloc_count(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_VIS_SHARP,
            p_vis.get_hidpi_sharpness_score(),
            c_vis.get_hidpi_sharpness_score(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_VIS_FLICKER,
            p_vis.get_temporal_3d_flicker_variance(),
            c_vis.get_temporal_3d_flicker_variance(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_VIS_SSIM,
            p_vis.get_reference_ssim(),
            c_vis.get_reference_ssim(),
        ),
        format_f64_diff_row(
            VERIFY_METRIC_VIS_PSNR,
            p_vis.get_reference_psnr_db(),
            c_vis.get_reference_psnr_db(),
        ),
        format_u64_diff_row(
            VERIFY_METRIC_VIS_GHOST_PX,
            p_vis.get_stale_ghost_pixel_count(),
            c_vis.get_stale_ghost_pixel_count(),
        ),
    ];
    rows.join("\n")
}

/// Executes `euv verify`, writes optional `--json-out`, validates report integrity, and returns exit status via `io::Result<String>`.
///
/// # Arguments
///
/// - `&VerifyCliOptions` - Parsed CLI verification options.
///
/// # Returns
///
/// - `io::Result<String>` - Formatted summary or JSON on verified `PASS`, or `Err` with diagnostics on `FAIL`.
pub(crate) fn execute_verify_command(options: &VerifyCliOptions) -> io::Result<String> {
    let VerifyCliOptions {
        suite,
        baseline,
        live_url,
        json_out,
        compare,
        viewports,
        fail_fast,
        json,
        diagnostics,
        query,
    } = options;
    if query.is_some() || *diagnostics {
        let Some(url_str) = live_url.as_deref() else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                VERIFY_ERR_DIAG_REQUIRES_LIVE,
            ));
        };
        let response_val: Value = match query.as_deref() {
            Some(raw_query) => {
                let _: Value = from_str::<Value>(raw_query).map_err(|err: serde_json::Error| {
                    Error::new(
                        ErrorKind::InvalidInput,
                        format!("{VERIFY_ERR_INVALID_QUERY_JSON}: {err}"),
                    )
                })?;
                send_live_bridge_json(
                    url_str,
                    VERIFY_HTTP_METHOD_POST,
                    VERIFY_HTTP_QUERY_PATH,
                    Some(raw_query),
                )?
            }
            None => {
                send_live_bridge_json(url_str, VERIFY_HTTP_METHOD_GET, VERIFY_HTTP_DIAG_PATH, None)?
            }
        };
        let pretty: String =
            to_string_pretty(&response_val).map_err(|err: serde_json::Error| {
                Error::new(ErrorKind::InvalidData, err.to_string())
            })?;
        if let Some(out_path) = json_out.as_ref() {
            write_verify_json_out(out_path, &pretty)?;
        }
        return Ok(pretty);
    }
    let resolved_baseline: Option<VerifyBaselineV1> = match baseline.as_ref() {
        Some(explicit_path) => Some(load_verify_baseline(explicit_path)?),
        None => None,
    };
    let prev_report_opt: Option<VerifyProtocolReportV1> = match compare.as_ref() {
        Some(prev_path) => Some(load_verify_report(prev_path)?),
        None => None,
    };
    let mut report: VerifyProtocolReportV1 = match live_url.as_deref() {
        Some(url_str) => {
            fetch_live_verify_report_with_flags(url_str, *suite, *viewports, *fail_fast)?
        }
        None => {
            let mut run_cfg: VerifyRunConfig = VerifyRunConfig::default();
            let _: &mut VerifyRunConfig = run_cfg
                .set_suite_filter(*suite)
                .set_commit_sha(resolve_git_commit_sha())
                .set_multi_viewport(*viewports)
                .set_fail_fast(*fail_fast);
            VerifyProtocolReportV1::run_headless(&run_cfg)
        }
    };
    if let Some(base_doc) = resolved_baseline.as_ref() {
        VerifyProtocolReportV1::apply_baseline_evaluation(&mut report, base_doc);
    }
    let validation_errors: Vec<String> =
        VerifyProtocolReportV1::validate_structure(&report, resolved_baseline.as_ref());
    let pretty_json: String = to_string_pretty(&report)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    if let Some(out_path) = json_out.as_ref() {
        write_verify_json_out(out_path, &pretty_json)?;
    }
    let rendered: String = if *json {
        pretty_json
    } else {
        let base_table: String = format_verify_report_table(&report);
        match prev_report_opt.as_ref() {
            Some(prev_rep) => {
                let diff_table: String = format_verify_comparison_table(prev_rep, &report);
                format!("{base_table}\n{diff_table}")
            }
            None => base_table,
        }
    };
    if !validation_errors.is_empty() {
        let joined: String = validation_errors.join("\n  - ");
        return Err(Error::other(format!(
            "{rendered}\n{VERIFY_ERR_INVALID_REPORT}:\n  - {joined}"
        )));
    }
    if report.get_verdict() == VerifyVerdict::Pass {
        Ok(rendered)
    } else {
        Err(Error::other(rendered))
    }
}
