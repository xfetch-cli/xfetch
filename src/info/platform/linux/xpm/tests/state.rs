use super::super::count_xpm_aur_packages;
use super::fixture::temp_dir;
use std::collections::HashSet;

// Count xpm aur packages sums outputs.
#[test]
fn test_count_xpm_aur_packages_sums_outputs() {
    let dir = temp_dir("aur_state");
    let state = dir.join("state.json");
    std::fs::write(
        &state,
        r#"{
            "schema": 1,
            "packages": {
                "yay": {
                    "base": "yay",
                    "version": "1.0",
                    "commit": "abc",
                    "installed_at": 1,
                    "explicit": true,
                    "packages": ["yay", "yay-debug"]
                },
                "old": {
                    "base": "old",
                    "version": "2.0",
                    "commit": "def",
                    "installed_at": 2,
                    "explicit": false,
                    "packages": []
                },
                "stale": {
                    "base": "stale",
                    "version": "3.0",
                    "commit": "ghi",
                    "installed_at": 3,
                    "explicit": false,
                    "packages": ["stale-pkg"]
                }
            }
        }"#,
    )
    .unwrap();

    let installed: HashSet<String> = ["yay", "yay-debug", "old"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(count_xpm_aur_packages(&state, &installed), Some(3));
    let _ = std::fs::remove_dir_all(&dir);
}

// Count xpm aur packages rejects invalid state.
#[test]
fn test_count_xpm_aur_packages_rejects_invalid_state() {
    let dir = temp_dir("aur_invalid");
    let state = dir.join("state.json");
    std::fs::write(&state, "not json").unwrap();
    let installed = HashSet::new();
    assert_eq!(count_xpm_aur_packages(&state, &installed), None);
    assert_eq!(
        count_xpm_aur_packages(&dir.join("missing.json"), &installed),
        None
    );
    let _ = std::fs::remove_dir_all(&dir);
}
