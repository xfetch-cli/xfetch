use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xfetch-share-test-{}-{}-{}",
        tag,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn command(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_xfetch"))
        .args(args)
        .env("XDG_CONFIG_HOME", dir.join("config"))
        .env("XDG_CACHE_HOME", dir.join("cache"))
        .env("XDG_STATE_HOME", dir.join("state"))
        .env("HOME", dir.join("home"))
        .env("TERM", "xterm-256color")
        .env_remove("KITTY_WINDOW_ID")
        .output()
        .expect("run xfetch")
}

fn write_config(dir: &Path, body: &str) -> PathBuf {
    let config_dir = dir.join("config").join("xfetch");
    fs::create_dir_all(&config_dir).expect("create config dir");
    let path = config_dir.join("config.jsonc");
    fs::write(&path, body).expect("write config");
    path
}

fn text_output(output: &Output) -> String {
    assert!(
        output.status.success(),
        "xfetch failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout.clone()).expect("read stdout")
}

fn json_output(output: &Output) -> Value {
    assert!(
        output.status.success(),
        "xfetch failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("parse JSON stdout")
}

fn has_line(text: &str, key: &str) -> bool {
    text.lines()
        .any(|line| line.starts_with(&format!("{key}: ")))
}

#[test]
fn share_text_is_plain_and_hides_sensitive_modules() {
    let dir = temp_dir("text");
    write_config(
        &dir,
        r#"{
            "modules": [
                "os", "kernel", "hostname", "user", "shell", "cpu", "disk",
                "local_ip", "local_ip:v6", "public_ip", "interfaces", "header",
                "palette"
            ]
        }"#,
    );

    let text = text_output(&command(&dir, &["--share"]));

    assert!(has_line(&text, "os"));
    assert!(has_line(&text, "kernel"));
    assert!(has_line(&text, "cpu"));
    assert!(has_line(&text, "disk"));
    for hidden in [
        "user",
        "hostname",
        "header",
        "local_ip",
        "local_ip:v6",
        "public_ip",
        "interfaces",
        "palette",
    ] {
        assert!(!has_line(&text, hidden), "share mode exposed {hidden}");
    }
    assert!(!text.contains('\u{1b}'), "share mode emitted ANSI escapes");
    assert!(!text.contains('●'), "share mode emitted module icons");
}

#[test]
fn share_hide_adds_modules_to_the_default_filter() {
    let dir = temp_dir("hide");
    let config = dir.join("custom.jsonc");
    fs::write(
        &config,
        r#"{
            "modules": ["os", "cpu", "disk", "hostname", "user"],
            "share_hide": ["disk"]
        }"#,
    )
    .expect("write config");

    let text = text_output(&command(
        &dir,
        &["--share", "--config", config.to_str().unwrap()],
    ));

    assert!(has_line(&text, "os"));
    assert!(has_line(&text, "cpu"));
    assert!(!has_line(&text, "disk"), "share_hide did not hide disk");
    assert!(!has_line(&text, "hostname"));
    assert!(!has_line(&text, "user"));
}

#[test]
fn share_json_returns_the_filtered_values() {
    let dir = temp_dir("json");
    let config = dir.join("custom.jsonc");
    fs::write(
        &config,
        r#"{
            "modules": ["os", "cpu", "disk", "hostname", "user"],
            "share_hide": ["disk"]
        }"#,
    )
    .expect("write config");

    let json = json_output(&command(
        &dir,
        &["--share", "--json", "--config", config.to_str().unwrap()],
    ));

    assert_eq!(json["schema_version"], 1);
    assert!(json["values"]["os"].is_string());
    assert!(json["values"]["cpu"].is_string());
    for hidden in ["disk", "hostname", "user"] {
        assert!(
            json["values"].get(hidden).is_none(),
            "share JSON exposed {hidden}"
        );
    }
}

#[test]
fn share_rejects_other_output_options() {
    let dir = temp_dir("reject");
    let output = command(&dir, &["--share", "--get", "hostname"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("xfetch --share"));
}

#[test]
fn share_rejects_other_layout_options() {
    let dir = temp_dir("layout");
    let output = command(&dir, &["--share", "--layout", "minimal"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn share_text_omits_custom_group_titles() {
    let dir = temp_dir("share-group-title");
    write_config(
        &dir,
        r#"{
            "layout": "minimal",
            "modules": [
                { "type": "group", "title": "Portatil de Laura", "modules": ["os"] }
            ]
        }"#,
    );

    let normal = text_output(&command(&dir, &[]));
    let shared = text_output(&command(&dir, &["--share"]));
    std::fs::remove_dir_all(&dir).expect("remove temporary test directory");

    assert!(
        normal.contains("Portatil de Laura"),
        "normal output lost the group title"
    );
    assert!(has_line(&shared, "os"), "share output lost the OS field");
    assert!(
        !shared.contains("Portatil de Laura"),
        "share output exposed the group title"
    );
}
