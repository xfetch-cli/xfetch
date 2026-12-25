mod bottom;
mod boxed;
mod pacman;
mod separators;

use super::render_classic;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::flatten_nodes;

pub fn render_classic_variants(
    nodes: &[RenderNode],
    config: &Config,
    variant: &str,
) -> Vec<String> {
    let flat_items = flatten_nodes(nodes);
    match variant {
        "box" => boxed::render_box(flat_items, config),
        "pacman" => pacman::render_pacman(flat_items, config),
        "line" | "dots" => separators::render_separators(flat_items, config, variant),
        "bottom_line" => bottom::render_bottom_line(flat_items, config),
        _ => render_classic(nodes, config),
    }
}
