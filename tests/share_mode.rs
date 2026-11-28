use std::process::Command;

#[test]
fn share_json_keeps_system_info_without_identifiers() {
    let output = Command::new(env!("CARGO_BIN_EXE_xfetch"))
        .args(["--share", "--json"])
        .output()
        .expect("run xfetch");

    assert!(
        output.status.success(),
        "xfetch --share --json should succeed (exit status: {})",
        output.status
    );

    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("parse xfetch JSON");
    let report = json.as_object().expect("expected a JSON object");

    assert!(report.get("os").and_then(|value| value.as_str()).is_some());
    for field in [
        "user",
        "hostname",
        "local_ip",
        "local_ip_v6",
        "public_ip",
        "network_interfaces",
    ] {
        if let Some(value) = report.get(field) {
            assert!(
                value.is_null() || value.as_str() == Some(""),
                "share mode exposed the field {field}"
            );
        }
    }
    if let Some(plugins) = report.get("plugins") {
        assert!(
            plugins.is_null() || plugins.as_object().is_some_and(|items| items.is_empty()),
            "share mode included plugin output"
        );
    }
}

#[test]
fn share_text_uses_only_diagnostic_fields() {
    let output = Command::new(env!("CARGO_BIN_EXE_xfetch"))
        .arg("--share")
        .output()
        .expect("run xfetch");

    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).expect("read share report");
    assert!(text.lines().any(|line| line.starts_with("OS: ")));
    assert!(text.lines().any(|line| line.starts_with("Architecture: ")));
    for line in text.lines() {
        assert!(
            ["OS: ", "OS version: ", "Architecture: ", "Kernel: "]
                .iter()
                .any(|prefix| line.starts_with(prefix)),
            "share mode printed an unexpected field"
        );
    }
}

#[test]
fn share_rejects_other_output_options() {
    let output = Command::new(env!("CARGO_BIN_EXE_xfetch"))
        .args(["--share", "--get", "hostname"])
        .output()
        .expect("run xfetch");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
