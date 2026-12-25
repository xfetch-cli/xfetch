use super::cosign::{IDENTITY_REGEXP, OIDC_ISSUER, cosign_args};
use std::path::Path;

// Cosign arguments pin the release identity.
#[test]
fn cosign_arguments_pin_the_release_identity() {
    let args = cosign_args(Path::new("bundle"), Path::new("sums"));
    let text: Vec<String> = args
        .iter()
        .map(|value| value.to_string_lossy().to_string())
        .collect();
    assert_eq!(text[0], "verify-blob");
    assert!(text.contains(&"--bundle".to_string()));
    assert!(text.contains(&IDENTITY_REGEXP.to_string()));
    assert!(text.contains(&OIDC_ISSUER.to_string()));
}
