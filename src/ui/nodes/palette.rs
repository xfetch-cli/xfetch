use crate::config::Config;

const SQUARES_STYLE: &str = "squares";
const CIRCLES_STYLE: &str = "circles";
const TRIANGLES_STYLE: &str = "triangles";
const LINES_STYLE: &str = "lines";
const ANSI_COLORS: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

pub(crate) fn format_palette(config: &Config) -> String {
    let style = config.palette_style.as_deref().unwrap_or(SQUARES_STYLE);
    let mut s = String::new();

    match style {
        SQUARES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m  \x1b[0m ", c + 40));
            }
        }
        CIRCLES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m●\x1b[0m ", c + 30));
            }
        }
        TRIANGLES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m▲\x1b[0m ", c + 30));
            }
        }
        LINES_STYLE => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m███\x1b[0m", c + 30));
            }
        }
        _ => {
            for c in ANSI_COLORS {
                s.push_str(&format!("\x1b[{}m  \x1b[0m ", c + 40));
            }
        }
    }
    s
}
