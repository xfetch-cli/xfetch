use crate::config::Config;
use crate::info::Info;
use crate::ui::layout;
use crate::ui::nodes::prepare_render_tree;
use crate::ui::print::LOGO_INFO_GAP;

/// Renders the module tree into content lines, fitting the logo column and
/// terminal width (same math as the regular draw path).
pub(super) fn build_content_lines(info: &Info, config: &Config, ascii_width: usize) -> Vec<String> {
    let nodes = prepare_render_tree(info, &config.modules, config);
    let term_width = crate::ui::terminal_size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let mut available_width = term_width.saturating_sub(ascii_width + gap);
    if available_width < 10 && term_width > 40 {
        available_width = term_width.saturating_sub(ascii_width.max(12));
    }
    let mut lines = layout::get_content_lines(&nodes, config, Some(available_width));
    if config.no_color {
        lines = lines
            .iter()
            .map(|line| console::strip_ansi_codes(line).to_string())
            .collect();
    }
    lines
}
