use super::push;
use crate::cli::doctor::report::{Fix, Status};

pub(crate) fn check_cache(
    checks: &mut Vec<crate::cli::doctor::Check>,
    fixes: &mut Vec<Fix>,
    fix: bool,
) {
    let cache = dirs::cache_dir()
        .map(|dir| dir.join("xfetch").join("cache.json"))
        .unwrap_or_else(|| std::path::PathBuf::from("cache.json"));
    if cache.exists() {
        let size = std::fs::metadata(&cache)
            .map(|meta| meta.len())
            .unwrap_or(0);
        let valid = std::fs::read_to_string(&cache)
            .ok()
            .and_then(|content| serde_json::from_str::<serde_json::Value>(&content).ok())
            .is_some();
        if !valid && fix {
            match std::fs::remove_file(&cache) {
                Ok(()) => {
                    fixes.push(Fix {
                        action: "remove-invalid-cache".to_string(),
                        detail: cache.display().to_string(),
                    });
                    push(
                        checks,
                        "cache",
                        "file",
                        Status::Ok,
                        format!("{} (removed invalid cache)", cache.display()),
                    );
                }
                Err(err) => push(
                    checks,
                    "cache",
                    "file",
                    Status::Fail,
                    format!("cannot remove '{}': {}", cache.display(), err),
                ),
            }
        } else {
            push(
                checks,
                "cache",
                "file",
                if valid { Status::Ok } else { Status::Warn },
                format!(
                    "{} ({size} bytes{})",
                    cache.display(),
                    if valid { "" } else { ", invalid JSON" }
                ),
            );
        }
    } else {
        push(
            checks,
            "cache",
            "file",
            Status::Ok,
            format!("{} (not created yet)", cache.display()),
        );
    }
}
