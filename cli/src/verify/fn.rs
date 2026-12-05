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
pub fn load_verify_baseline(path: &Path) -> io::Result<VerifyBaselineV1> {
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
    let trimmed: &str = base_url.trim().trim_end_matches('/');
    let Some(rest) = trimmed.strip_prefix(VERIFY_HTTP_PREFIX) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{VERIFY_ERR_INVALID_URL}: `{base_url}`"),
        ));
    };
    let (authority, prefix): (&str, &str) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    if authority.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{VERIFY_ERR_INVALID_URL}: `{base_url}`"),
        ));
    }
    let host_port: String = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:80")
    };
    Ok((host_port, prefix.to_string()))
}

/// Queries a live `DevAutomationBridge` at `live_url` via `GET /euv/verify-protocol?suite=...`.
///
/// # Arguments
///
/// - `&str` - Base HTTP URL of the live bridge.
/// - `VerifySuiteFilter` - Suite filter forwarded in the query string.
///
/// # Returns
///
/// - `io::Result<VerifyProtocolReportV1>` - Parsed live protocol report or transport/parse error.
pub fn fetch_live_verify_report(
    live_url: &str,
    suite: VerifySuiteFilter,
) -> io::Result<VerifyProtocolReportV1> {
    let (host_port, prefix): (String, String) = parse_verify_http_url(live_url)?;
    let path: String = format!("{prefix}{VERIFY_HTTP_PATH}?suite={}", suite.as_str());
    let mut stream: TcpStream = TcpStream::connect(&host_port)?;
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let req: String =
        format!("GET {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");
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
pub fn format_verify_report_table(report: &VerifyProtocolReportV1) -> String {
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
        "  {:<22} {:<6} {:>6}ms  anomalies={} themes={} min_wcag={} blur_err={}\n",
        VERIFY_ROW_UI,
        suite_status_tag(ui.get_status()),
        ui.get_elapsed_ms(),
        fmt_measured_u64(ui.get_anomaly_error_count()),
        fmt_measured_u64(ui.get_theme_pairs_checked()),
        fmt_measured_f64(ui.get_min_wcag_contrast_ratio()),
        fmt_measured_u64(ui.get_blur_zorder_violation_count()),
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
        "  {:<22} {:<6} {:>6}ms  sharpness={} wcag={} flicker_3d={} ssim={} psnr={}dB\n",
        VERIFY_ROW_VISUAL,
        suite_status_tag(vis.get_status()),
        vis.get_elapsed_ms(),
        fmt_measured_f64(vis.get_hidpi_sharpness_score()),
        fmt_measured_f64(vis.get_wcag_contrast_floor()),
        fmt_measured_f64(vis.get_temporal_3d_flicker_variance()),
        fmt_measured_f64(vis.get_reference_ssim()),
        fmt_measured_f64(vis.get_reference_psnr_db()),
    ));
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

/// Executes `euv verify`, writes optional `--json-out`, validates report integrity, and returns exit status via `io::Result<String>`.
///
/// # Arguments
///
/// - `&VerifyCliOptions` - Parsed CLI verification options.
///
/// # Returns
///
/// - `io::Result<String>` - Formatted summary or JSON on verified `PASS`, or `Err` with diagnostics on `FAIL`.
pub fn execute_verify_command(options: &VerifyCliOptions) -> io::Result<String> {
    let VerifyCliOptions {
        suite,
        baseline,
        live_url,
        json_out,
        fail_fast,
        json,
    } = options;
    let resolved_baseline: Option<VerifyBaselineV1> = match baseline.as_ref() {
        Some(explicit_path) => Some(load_verify_baseline(explicit_path)?),
        None => None,
    };
    let mut report: VerifyProtocolReportV1 = match live_url.as_deref() {
        Some(url_str) => fetch_live_verify_report(url_str, *suite)?,
        None => {
            let mut run_cfg: VerifyRunConfig = VerifyRunConfig::default();
            let _: &mut VerifyRunConfig = run_cfg
                .set_suite_filter(*suite)
                .set_commit_sha(resolve_git_commit_sha())
                .set_fail_fast(*fail_fast);
            run_headless_verify_protocol(&run_cfg)
        }
    };
    if let Some(base_doc) = resolved_baseline.as_ref() {
        apply_baseline_evaluation(&mut report, base_doc);
    }
    let validation_errors: Vec<String> =
        validate_verify_report_structure(&report, resolved_baseline.as_ref());
    let pretty_json: String = to_string_pretty(&report)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    if let Some(out_path) = json_out.as_ref() {
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(out_path, &pretty_json)?;
    }
    let rendered: String = if *json {
        pretty_json
    } else {
        format_verify_report_table(&report)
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
