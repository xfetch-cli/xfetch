use super::*;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

// Sha256 matches known vector.
#[test]
fn sha256_matches_known_vector() {
    assert_eq!(sha256_hex(b"abc"), ABC);
}

// Normalize accepts uppercase and whitespace.
#[test]
fn normalize_accepts_uppercase_and_whitespace() {
    assert_eq!(
        normalize_sha256(&format!("  {}  ", ABC.to_ascii_uppercase())).expect("normalize"),
        ABC
    );
}

// Normalize rejects wrong length and non hex.
#[test]
fn normalize_rejects_wrong_length_and_non_hex() {
    assert!(normalize_sha256("abc").is_err());
    assert!(normalize_sha256(&"z".repeat(64)).is_err());
    // Odd lengths must not be accepted even when the characters are hex.
    assert!(normalize_sha256(&"a".repeat(63)).is_err());
}

// Verify matches expected digest.
#[test]
fn verify_matches_expected_digest() {
    assert!(verify_sha256(b"abc", ABC).is_ok());
    assert!(verify_sha256(b"abc", &ABC.to_ascii_uppercase()).is_ok());
}

// Verify reports mismatch with both digests.
#[test]
fn verify_reports_mismatch_with_both_digests() {
    let other = "0".repeat(64);
    let err = verify_sha256(b"abc", &other).expect_err("mismatch");
    assert!(err.contains(&other));
    assert!(err.contains(ABC));
}
