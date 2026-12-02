use console::strip_ansi_codes;
use crossterm::style::Color;

pub(crate) const LOGO_INFO_GAP: &str = "  ";

pub(crate) fn truncate_line(line: &str, max_visible: usize) -> String {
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

pub(super) fn visible_width(value: &str) -> usize {
    let stripped = console::strip_ansi_codes(value);
    console::measure_text_width(&stripped)
}

const DEFAULT_LOGO_COLOR: Color = Color::Rgb {
    r: 128,
    g: 128,
    b: 128,
};

#[cfg(unix)]
mod daemon;
mod frame;
mod output;
#[cfg(unix)]
mod terminal;
#[cfg(all(test, unix))]
mod tests;

#[cfg(unix)]
pub use daemon::{
    DaemonState, build_daemon_frame_buffer, daemon_move_to_prompt, daemon_prepare,
    print_daemon_output,
};
#[allow(unused_imports)]
pub use frame::{FrameGeometry, compute_frame_geometry};
pub(crate) use frame::{print_animated_output, print_effect_output};
pub use output::{print_output, print_output_right, print_stacked_output};
#[cfg(unix)]
pub use terminal::{restore_terminal, terminal_hung_up};
