mod classic;
mod colors;
mod format;
mod layouts;
#[cfg(test)]
mod tests;

pub use classic::{render_classic, render_classic_variants, render_compact, render_minimal};
pub use colors::{color_sgr, get_color_code};
pub(super) use format::{BORDER_COLOR, BOX_PADDING, SECTION_COLOR, display_key};
#[allow(unused_imports)]
pub use format::{flatten_nodes, format_key, format_line, format_line_content};
pub use layouts::{render_section, render_section_box, render_side_block, render_tree};
