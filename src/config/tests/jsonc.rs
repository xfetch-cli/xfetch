use super::support::parse_jsonc_str;
use crate::config::parse_jsonc_str_strict;

// Strict jsonc reports line and column.
#[test]
fn test_strict_jsonc_reports_line_and_column() {
    let error = parse_jsonc_str_strict("{ \"layout\": ").expect_err("must fail");
    assert!(error.contains("line"), "{error}");
    assert!(error.contains("column"), "{error}");
}
// Parse jsonc strips utf8 bom.
#[test]
fn test_parse_jsonc_strips_utf8_bom() {
    // PowerShell 5.1 `Set-Content -Encoding UTF8` writes the BOM.
    let jsonc = "\u{feff}{ \"layout\": \"section\" }";
    let parsed = parse_jsonc_str(jsonc).expect("BOM-prefixed jsonc should parse");
    assert_eq!(parsed["layout"], "section");
}
