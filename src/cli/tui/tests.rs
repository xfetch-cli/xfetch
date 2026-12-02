use super::allowed_args;

// Allowed args accepts only tui and config.
#[test]
fn allowed_args_accepts_only_tui_and_config() {
    assert!(allowed_args(["--tui", "--config", "x.jsonc"]));
    assert!(allowed_args(["--tui", "--config=x.jsonc"]));
    assert!(!allowed_args(["--tui", "--json"]));
    assert!(!allowed_args(["--tui", "--config"]));
}
