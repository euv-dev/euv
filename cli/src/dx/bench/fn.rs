use super::*;

/// Extracts flat numeric latency/memory metrics from either a `VerifyProtocolReportV1` JSON payload or a flat `{ "metrics": { ... } }` benchmark JSON file.
///
/// # Arguments
///
/// - `&Value` - Parsed JSON root value.
///
/// # Returns
///
/// - `BTreeMap<String, f64>` - Deterministically ordered numeric metrics map.
#[must_use]
pub(crate) fn extract_bench_metrics(root: &Value) -> BTreeMap<String, f64> {
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    let source_obj: Option<&Map<String, Value>> = root
        .get(BENCH_JSON_KEY_METRICS)
        .and_then(Value::as_object)
        .or_else(|| {
            root.get(BENCH_JSON_KEY_SUITES)
                .and_then(|suites: &Value| suites.get(BENCH_JSON_KEY_PERF))
                .and_then(Value::as_object)
        })
        .or_else(|| root.as_object());
    if let Some(obj) = source_obj {
        for (key, val) in obj.iter() {
            if let Some(num) = val.as_f64() {
                let _: Option<f64> = out.insert(key.clone(), num);
            } else if let Some(inner) = val
                .as_object()
                .and_then(|map: &Map<String, Value>| map.get(BENCH_JSON_KEY_VALUE))
                .and_then(Value::as_f64)
            {
                let _: Option<f64> = out.insert(key.clone(), inner);
            }
        }
    }
    out
}

/// Compares `current_path` against `baseline_path` under the `max_regression_pct` regression budget.
///
/// # Arguments
///
/// - `&Path` - Current benchmark JSON file path.
/// - `&Path` - Baseline benchmark JSON file path.
/// - `f64` - Maximum permitted percentage regression (`>= 0.0`).
///
/// # Returns
///
/// - `io::Result<BenchCompareReport>` - Detailed comparison report or I/O parse error.
pub(crate) fn compare_bench_snapshots(
    current_path: &Path,
    baseline_path: &Path,
    max_regression_pct: f64,
) -> io::Result<BenchCompareReport> {
    if !current_path.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{BENCH_ERR_MISSING_FILE}: {}", current_path.display()),
        ));
    }
    if !baseline_path.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{BENCH_ERR_MISSING_FILE}: {}", baseline_path.display()),
        ));
    }
    let cur_raw: String = fs::read_to_string(current_path)?;
    let base_raw: String = fs::read_to_string(baseline_path)?;
    let cur_val: Value = from_str(&cur_raw)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    let base_val: Value = from_str(&base_raw)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    let cur_metrics: BTreeMap<String, f64> = extract_bench_metrics(&cur_val);
    let base_metrics: BTreeMap<String, f64> = extract_bench_metrics(&base_val);
    let ceiling: f64 = max_regression_pct.max(0.0);
    let mut deltas: Vec<BenchMetricDelta> = Vec::new();
    let mut all_passed: bool = true;
    for (name, base_num) in base_metrics.iter() {
        let Some(cur_num) = cur_metrics.get(name) else {
            continue;
        };
        let delta_pct: f64 = if *base_num > 0.0 {
            ((*cur_num - *base_num) / *base_num) * 100.0
        } else if *cur_num > 0.0 {
            100.0
        } else {
            0.0
        };
        let regressed: bool = delta_pct > ceiling;
        if regressed {
            all_passed = false;
        }
        deltas.push(BenchMetricDelta::new(
            name.clone(),
            *base_num,
            *cur_num,
            delta_pct,
            regressed,
        ));
    }
    if deltas.is_empty() {
        return Err(Error::new(ErrorKind::InvalidData, BENCH_ERR_NO_METRICS));
    }
    Ok(BenchCompareReport::new(
        baseline_path.to_path_buf(),
        current_path.to_path_buf(),
        ceiling,
        all_passed,
        deltas,
    ))
}

/// Formats a `BenchCompareReport` as a clean human-readable regression table.
///
/// # Arguments
///
/// - `&BenchCompareReport` - Benchmark comparison outcome.
///
/// # Returns
///
/// - `String` - Formatted regression summary.
#[must_use]
pub(crate) fn format_bench_compare_report(report: &BenchCompareReport) -> String {
    let verdict: &str = if report.get_passed() {
        BENCH_BADGE_PASS
    } else {
        BENCH_BADGE_FAIL
    };
    let mut out: String = format!(
        "[{verdict}] euv bench compare (max regression <= {:.1}%): {} vs {}",
        report.get_max_regression_pct(),
        report.get_current_path().display(),
        report.get_baseline_path().display(),
    );
    for row in report.get_deltas().iter() {
        let row_badge: &str = if row.get_regressed() {
            BENCH_BADGE_FAIL
        } else {
            BENCH_BADGE_PASS
        };
        out.push_str(&format!(
            "\n  - [{}] {}: {:.3} -> {:.3} ({:+.2}%)",
            row_badge,
            row.get_metric(),
            row.get_baseline(),
            row.get_current(),
            row.get_delta_pct(),
        ));
    }
    out
}
