use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xfetch_test_xpm_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn package(db: &Path, name: &str, origin: Option<&str>) {
    let dir = db.join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(VERSION_FILE), "1.0-1").unwrap();
    if let Some(origin) = origin {
        std::fs::write(dir.join(ORIGIN_FILE), origin).unwrap();
    }
}

// Installed package names skips incomplete entries.
#[test]
fn test_installed_package_names_skips_incomplete_entries() {
    let db = temp_dir("xpm_total");
    package(&db, "foo", Some("x"));
    package(&db, "bar", Some("core"));
    std::fs::create_dir_all(db.join("incomplete")).unwrap();
    std::fs::create_dir_all(db.join(".partial")).unwrap();
    std::fs::write(db.join(".partial").join(VERSION_FILE), "1.0").unwrap();
    std::fs::write(db.join("db.lck"), "").unwrap();

    let installed = installed_package_names(&db).unwrap();
    assert_eq!(installed.len(), 2);
    assert!(installed.contains("foo"));
    assert!(installed.contains("bar"));
    let _ = std::fs::remove_dir_all(&db);
}

// Pacman package names reads desc and xpm style entries.
#[test]
fn test_pacman_package_names_reads_desc_and_xpm_style_entries() {
    let db = temp_dir("pacman_total");
    let desc_dir = db.join("foo-1.0-1");
    std::fs::create_dir_all(&desc_dir).unwrap();
    std::fs::write(
        desc_dir.join(PACMAN_DESC_FILE),
        "%NAME%\nfoo\n\n%VERSION%\n1.0-1\n",
    )
    .unwrap();
    package(&db, "bar", None);
    std::fs::create_dir_all(db.join("incomplete-1.0-1")).unwrap();
    std::fs::write(db.join("db.lck"), "").unwrap();

    let names = pacman_package_names(&db).unwrap();
    assert_eq!(names.len(), 2);
    assert!(names.contains("foo"));
    assert!(names.contains("bar"));
    let _ = std::fs::remove_dir_all(&db);
}

// Count xp packages filters by native origin.
#[test]
fn test_count_xp_packages_filters_by_native_origin() {
    let db = temp_dir("xp_total");
    package(&db, "native-a", Some("x"));
    package(&db, "native-b", Some("x\n"));
    package(&db, "arch", Some("core"));
    package(&db, "local", Some("local"));
    package(&db, "no-origin", None);

    let installed = installed_package_names(&db).unwrap();
    assert_eq!(count_xp_packages(&db, &installed, &["x"]), 2);
    assert_eq!(count_xp_packages(&db, &installed, &["x", "x-extra"]), 2);
    let _ = std::fs::remove_dir_all(&db);
}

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
