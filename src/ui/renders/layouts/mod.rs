mod section;
mod section_box;
mod side_block;
mod tree;

pub use section::render_section;
pub use section_box::render_section_box;
pub use side_block::render_side_block;
pub use tree::render_tree;

fn prefix_width(icon: &str, key: &str) -> usize {
    let icon_w = console::measure_text_width(icon);
    let key_w = console::measure_text_width(key);
    1 + icon_w + 1 + key_w + 2
}
