pub(crate) fn remove_top_level_key(content: &str, key: &str) -> Option<String> {
    let double = format!("\"{}\"", key);
    let single = format!("'{}'", key);
    let bare = format!("{}:", key);
    let mut changed = false;
    let mut output = String::new();
    for line in content.lines() {
        let trimmed = line.trim_start();
        let is_key = trimmed.starts_with(&double)
            || trimmed.starts_with(&single)
            || trimmed.starts_with(&bare);
        if !changed && is_key {
            changed = true;
            continue;
        }
        output.push_str(line);
        output.push('\n');
    }
    changed.then_some(output)
}
