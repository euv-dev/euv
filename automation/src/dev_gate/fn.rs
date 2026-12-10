use super::*;

/// Parses live verification HTTP query/body options into the shared protocol request.
///
/// # Arguments
///
/// - `&str` - Raw HTTP query string without the leading separator.
/// - `&str` - Raw HTTP request body.
///
/// # Returns
///
/// - `AiSchemaRequest` - Verification request with normalized suite and flags.
#[must_use]
pub(crate) fn parse_verify_protocol_http_request(query: &str, body: &str) -> AiSchemaRequest {
    let query_suite: Option<VerifySuiteFilter> = query
        .split('&')
        .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_SUITE_PREFIX))
        .and_then(VerifySuiteFilter::parse_filter);
    let query_viewports: Option<bool> = query
        .split('&')
        .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_VIEWPORTS_PREFIX))
        .map(|value: &str| value == HTTP_QUERY_TRUE);
    let query_fail_fast: Option<bool> = query
        .split('&')
        .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_FAIL_FAST_PREFIX))
        .map(|value: &str| value == HTTP_QUERY_TRUE);
    let body_value: Option<Value> = if body.is_empty() {
        None
    } else {
        from_str::<Value>(body).ok()
    };
    let body_suite: Option<VerifySuiteFilter> = body_value
        .as_ref()
        .and_then(|value: &Value| value.get(VERIFY_SUITE_ARG_KEY))
        .and_then(Value::as_str)
        .and_then(VerifySuiteFilter::parse_filter);
    let body_viewports: Option<bool> = body_value
        .as_ref()
        .and_then(|value: &Value| value.get(VERIFY_VIEWPORTS_ARG_KEY))
        .and_then(Value::as_bool);
    let body_fail_fast: Option<bool> = body_value
        .as_ref()
        .and_then(|value: &Value| value.get(VERIFY_FAIL_FAST_KEY))
        .and_then(Value::as_bool);
    AiSchemaRequest::VerifyProtocol {
        suite: query_suite.or(body_suite).unwrap_or(VerifySuiteFilter::All),
        fail_fast: query_fail_fast.or(body_fail_fast).unwrap_or(false),
        multi_viewport: query_viewports.or(body_viewports).unwrap_or(false),
    }
}
