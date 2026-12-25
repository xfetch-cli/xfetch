use super::super::template::{CustomXWidth, render_template, visual_len};
use super::row::Row;
use super::settings::Settings;

pub(super) fn compute_width(
    rows: &[Row],
    settings: &Settings,
    top_title: &str,
    available_width: Option<usize>,
) -> usize {
    let side_len = visual_len(&settings.left) + visual_len(&settings.right) + settings.padding * 2;
    let mut width = 0usize;
    for l in &settings.cx.header_lines {
        width = width.max(visual_len(&render_template(l, "", "", 0)));
    }
    for l in &settings.cx.footer_lines {
        width = width.max(visual_len(&render_template(l, "", "", 0)));
    }
    for row in rows {
        match row {
            Row::Line(s) => width = width.max(visual_len(s) + side_len),
            Row::Template { tpl, title } => {
                width = width.max(visual_len(&render_template(tpl, title, "", 0)))
            }
        }
    }
    width = width.max(visual_len(&render_template(
        &settings.top_tpl,
        top_title,
        "",
        0,
    )));
    width = width.max(visual_len(&render_template(
        &settings.bottom_tpl,
        "",
        "",
        0,
    )));

    let stretch = match &settings.cx.width {
        Some(CustomXWidth::Fixed(n)) => Some(*n),
        Some(CustomXWidth::Mode(m)) if m == "full" => {
            available_width.map(|w| w.saturating_sub(settings.cx.full_margin.unwrap_or(2)))
        }
        _ => None,
    };
    if let Some(w) = stretch {
        width = width.max(w);
    }
    width
}
