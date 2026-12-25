/// Validates a guest name before it is used in a filesystem path.
///
/// Only `[A-Za-z0-9._-]` is accepted; empty names, `.`/`..` and path
/// separators are rejected.
pub fn validate_guest_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Guest name must not be empty".to_string());
    }
    if name == "." || name == ".." {
        return Err(format!("Invalid guest name '{}'", name));
    }
    if name.contains('/') || name.contains('\\') {
        return Err(format!(
            "Invalid guest name '{}': path separators are not allowed",
            name
        ));
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(format!(
            "Invalid guest name '{}': only ASCII letters, digits, '.', '_' and '-' are allowed",
            name
        ));
    }
    Ok(())
}

/// Rejects repository values that `git clone` could parse as options.
pub fn validate_repo(repo: &str) -> Result<(), String> {
    if repo.is_empty() {
        return Err("Repository URL must not be empty".to_string());
    }
    if repo.starts_with('-') {
        return Err(format!(
            "Invalid repository '{}': values starting with '-' are not allowed",
            repo
        ));
    }
    if repo.contains('\0') {
        return Err("Invalid repository: NUL bytes are not allowed".to_string());
    }
    Ok(())
}

/// Validates a catalog reference before it is passed to `git fetch`.
pub fn validate_reference(reference: &str) -> Result<(), String> {
    if reference.is_empty() {
        return Err("Reference must not be empty".to_string());
    }
    if reference.starts_with('-') {
        return Err(format!(
            "Invalid reference '{}': values starting with '-' are not allowed",
            reference
        ));
    }
    if reference.contains("..") {
        return Err(format!(
            "Invalid reference '{}': '..' is not allowed",
            reference
        ));
    }
    if reference
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
    {
        return Err(format!(
            "Invalid reference '{}': control characters, whitespace and backslashes are not allowed",
            reference
        ));
    }
    Ok(())
}
