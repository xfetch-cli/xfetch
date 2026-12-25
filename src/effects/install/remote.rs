use super::build_and_install_effect;
use crate::effects::EFFECT_PREFIX;
use std::fs;

pub(super) fn install_remote_effect(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(EFFECT_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!(
        "Fetching effect '{}' from {}...",
        name, repo_display
    ));

    if let Err(err) =
        crate::install_support::clone_repository(repo_url, &temp_dir, "effect", reference)
    {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    // The official repository nests effect crates under `effects/effects/`;
    // forks may keep them at the root or one level down.
    let effect_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "effects");

    let Some(effect_path) = effect_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Effect '{}' not found in repository '{}'.\n\
             Available effects can be found in the repository root or under {}/tree/main/effects",
            name, repo_display, repo_display
        ));
    };

    let result = build_and_install_effect(&effect_path, name, sha256);

    let _ = fs::remove_dir_all(&work_dir);
    result
}
