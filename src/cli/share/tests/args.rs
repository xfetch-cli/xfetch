use super::super::allowed::allowed_args;

// Share arguments allow only the supported flags.
#[test]
fn share_arguments_allow_only_the_supported_flags() {
    assert!(allowed_args(["--share"]));
    assert!(allowed_args(["--share", "--json"]));
    assert!(allowed_args(["--config", "config.jsonc", "--share"]));
    assert!(allowed_args(["--share", "--config=config.jsonc"]));
    assert!(allowed_args(["--share", "-c", "config.jsonc"]));
    assert!(allowed_args(["--share", "-cconfig.jsonc"]));
    assert!(!allowed_args(["--share", "--get", "hostname"]));
    assert!(!allowed_args(["--share", "--layout", "minimal"]));
    assert!(!allowed_args(["--share", "--config"]));
}
