use console::strip_ansi_codes;
use crossterm::style::Color;

pub const LOGO_INFO_GAP: &str = "  ";

pub fn truncate_line(line: &str, max_visible: usize) -> String {
    let stripped_len = console::measure_text_width(&strip_ansi_codes(line));
    if stripped_len <= max_visible {
        return line.to_string();
    }
    let mut result = String::new();
    let mut visible = 0;
    let budget = max_visible.saturating_sub(3);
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
        } else {
            let ch_width = console::measure_text_width(&ch.to_string());
            if visible + ch_width > budget {
                result.push_str("...");
                break;
            }
            result.push(ch);
            visible += ch_width;
        }
    }
    result
}

pub fn visible_width(value: &str) -> usize {
    let stripped = console::strip_ansi_codes(value);
    console::measure_text_width(&stripped)
}

pub const DEFAULT_LOGO_COLOR: Color = Color::Rgb {
    r: 128,
    g: 128,
    b: 128,
};
