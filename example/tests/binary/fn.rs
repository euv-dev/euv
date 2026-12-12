use super::*;

#[test]
fn version_query_reports_the_packaged_binary_and_ignores_option_values() {
    let args: Vec<String> = vec!["renamed-client".to_string(), "--version".to_string()];
    let expected: String = format!("euv-example {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(binary_version(&args), Some(expected.as_str()));
    assert_eq!(binary_version(&args[..1]), None);
    let value: Vec<String> = vec![
        "renamed-client".to_string(),
        "--capture-dir".to_string(),
        "--version".to_string(),
    ];
    assert_eq!(binary_version(&value), None);
}
