use console::strip_ansi_codes;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CustomXWidth {
    Mode(String),
    Fixed(usize),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct CustomX {
    pub top: Option<String>,
    pub bottom: Option<String>,
    pub left: Option<String>,
    pub right: Option<String>,
    pub fill: Option<String>,
    pub padding: Option<usize>,
    pub width: Option<CustomXWidth>,
    pub full_margin: Option<usize>,
    pub group_title: Option<String>,
    pub divider: Option<String>,
    pub divider_between: Option<String>,
    pub module_top: Option<String>,
    pub module_bottom: Option<String>,
    pub header_lines: Vec<String>,
    pub footer_lines: Vec<String>,
}

impl Default for CustomX {
    fn default() -> Self {
        Self {
            top: Some("╭─ {title}{fill}╮".to_string()),
            bottom: Some("╰{fill}╯".to_string()),
            left: Some("│".to_string()),
            right: Some("│".to_string()),
            fill: Some("─".to_string()),
            padding: Some(1),
            width: None,
            full_margin: Some(2),
            group_title: Some("── {title} ──".to_string()),
            divider: Some(String::new()),
            divider_between: Some("groups".to_string()),
            module_top: Some(String::new()),
            module_bottom: Some(String::new()),
            header_lines: Vec::new(),
            footer_lines: Vec::new(),
        }
    }
}

pub(crate) fn visual_len(s: &str) -> usize {
    console::measure_text_width(&strip_ansi_codes(s))
}

pub(crate) fn render_template(tpl: &str, title: &str, fill: &str, width: usize) -> String {
    let fill = if fill.is_empty() { " " } else { fill };
    let t = if title.is_empty() {
        tpl.replace(" {title}", "").replace("{title}", "")
    } else {
        tpl.replace("{title}", title)
    };

    if t.contains("{fill}") {
        let base = t.replace("{fill}", "");
        let base_len = visual_len(&base);
        let need = width.saturating_sub(base_len);
        let fill_len = visual_len(fill).max(1);
        let full = need / fill_len;
        let rem = need % fill_len;
        let mut rep = fill.repeat(full);
        rep.push_str(&fill.chars().take(rem).collect::<String>());
        t.replace("{fill}", &rep)
    } else {
        let len = visual_len(&t);
        if len < width {
            let need = width - len;
            let fill_len = visual_len(fill).max(1);
            let full = need / fill_len;
            let rem = need % fill_len;
            let mut s = t;
            s.push_str(&fill.repeat(full));
            s.push_str(&fill.chars().take(rem).collect::<String>());
            s
        } else {
            t
        }
    }
}
