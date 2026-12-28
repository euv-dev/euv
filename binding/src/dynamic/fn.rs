/// Normalizes a dynamic route path identically to `DynamicUpdateHub` (`"/"` prefix, no trailing slash unless root).
///
/// # Arguments
///
/// - `&str` - Raw route path input.
///
/// # Returns
///
/// - `String` - Normalized route key.
#[must_use]
pub(crate) fn normalize_route_key(route: &str) -> String {
    let trimmed: &str = route.trim();
    if trimmed.is_empty() || trimmed == "/" {
        return "/".to_string();
    }
    let stripped: &str = trimmed.trim_end_matches('/');
    if stripped.is_empty() {
        "/".to_string()
    } else if stripped.starts_with('/') {
        stripped.to_string()
    } else {
        format!("/{stripped}")
    }
}
