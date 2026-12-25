use super::*;

#[test]
fn separates_failures_from_already_installed() {
    let mut report = InstallReport::default();
    report.installed.push("fresh".to_string());
    report
        .skipped
        .push(SkippedAddon::already_installed("present"));
    report
        .skipped
        .push(SkippedAddon::new("broken", "download failed"));

    assert_eq!(report.failure_count(), 1);
    let failures = report.failures().collect::<Vec<_>>();
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].name, "broken");
    assert!(failures[0].reason.contains("download failed"));
    let present = report.already_installed().collect::<Vec<_>>();
    assert_eq!(present.len(), 1);
    assert_eq!(present[0].name, "present");
}
