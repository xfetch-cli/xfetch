use console::strip_ansi_codes;

/// Copy of the Unix truncation in `ui/print.rs` (private there), so both
/// platforms cut ANSI-colored lines the same way.
pub(in crate::ui::win_daemon) fn truncate_line(line: &str, max_visible: usize) -> String {
    let stripped_len = console::measure_text_width(&strip_ansi_codes(line));
    if stripped_len <= max_visible {
        return line.to_string();
    }
    let mut result = String::new();
    let mut visible = 0;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            result.push(ch);
            if chars.next() == Some('[') {
                result.push('[');
                loop {
                    match chars.next() {
                        Some(c) if c.is_ascii_alphabetic() && c != '[' => {
                            result.push(c);
                            break;
                        }
                        Some(c) => result.push(c),
                        None => break,
                    }
                }
            }
        } else if visible < max_visible {
            result.push(ch);
            visible += 1;
        } else {
            result.push_str("...");
            break;
        }
    }
    result
}
