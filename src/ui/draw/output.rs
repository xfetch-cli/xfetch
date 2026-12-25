use crate::config::Config;
use crate::ui::{layout, print};

pub(super) fn print_final(
    ascii_lines: Vec<String>,
    image_printed: bool,
    ascii_width: usize,
    image_height: usize,
    content_lines: Vec<String>,
    config: &Config,
    right: bool,
) {
    if layout::is_minimal(config.layout.as_ref()) {
        for line in &content_lines {
            println!("{}", line);
        }
        return;
    }

    if layout::is_vertical(config.layout.as_ref()) {
        print::print_stacked_output(
            ascii_lines,
            image_printed,
            image_height,
            content_lines,
            config,
            !layout::is_bottom(config.layout.as_ref()),
        );
        return;
    }

    if right {
        print::print_output_right(
            ascii_lines,
            image_printed,
            ascii_width,
            image_height,
            content_lines,
            config,
            false,
        );
        return;
    }

    print::print_output(
        ascii_lines,
        image_printed,
        ascii_width,
        image_height,
        content_lines,
        config,
        false,
    );
}
