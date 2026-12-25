use std::ffi::OsString;
use std::path::Path;

pub(super) const IDENTITY_REGEXP: &str =
    "https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@.*";
pub(super) const OIDC_ISSUER: &str = "https://token.actions.githubusercontent.com";

pub(super) fn cosign_args(bundle: &Path, sums: &Path) -> Vec<OsString> {
    vec![
        "verify-blob".into(),
        "--bundle".into(),
        bundle.as_os_str().to_os_string(),
        "--certificate-identity-regexp".into(),
        IDENTITY_REGEXP.into(),
        "--certificate-oidc-issuer".into(),
        OIDC_ISSUER.into(),
        sums.as_os_str().to_os_string(),
    ]
}

pub(super) fn require_signature() -> bool {
    std::env::var("XFETCH_REQUIRE_SIGNATURE")
        .ok()
        .is_some_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes"
            )
        })
}
