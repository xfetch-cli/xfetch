use super::super::*;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use console::strip_ansi_codes;

fn right_border_widths(lines: &[String]) -> Vec<usize> {
    lines
        .iter()
        .map(|line| console::measure_text_width(&strip_ansi_codes(line)))
        .collect()
}

// Render classic box cjk width.
#[test]
fn test_render_classic_box_cjk_width() {
    let config = Config::default();
    let nodes = vec![
        RenderNode::Line {
            key: "os".to_string(),
            value: "Linux".to_string(),
            icon: "\u{f17c}".to_string(),
        },
        RenderNode::Line {
            key: "plugin:banner-text".to_string(),
            value: "秘密の距離".to_string(),
            icon: String::new(),
        },
    ];

    let lines = render_classic_variants(&nodes, &config, "box");
    let widths = right_border_widths(&lines);
    assert!(
        widths.windows(2).all(|window| window[0] == window[1]),
        "{widths:?}"
    );
}

// Render section box cjk width.
#[test]
fn test_render_section_box_cjk_width() {
    let config = Config::default();
    let nodes = vec![RenderNode::Group {
        title: "Test".to_string(),
        children: vec![
            RenderNode::Line {
                key: "os".to_string(),
                value: "Linux".to_string(),
                icon: "\u{f17c}".to_string(),
            },
            RenderNode::Line {
                key: "plugin:banner-text".to_string(),
                value: "秘密の距離".to_string(),
                icon: String::new(),
            },
        ],
    }];

    let lines = render_section_box(&nodes, &config);
    let widths = right_border_widths(&lines);
    assert!(
        widths.windows(2).all(|window| window[0] == window[1]),
        "{widths:?}"
    );
}

// Render side block cjk width.
#[test]
fn test_render_side_block_cjk_width() {
    let config = Config::default();
    let nodes = vec![
        RenderNode::Line {
            key: "os".to_string(),
            value: "Linux".to_string(),
            icon: "\u{f17c}".to_string(),
        },
        RenderNode::Line {
            key: "plugin:banner-text".to_string(),
            value: "秘密の距離".to_string(),
            icon: String::new(),
        },
    ];

    let lines = render_side_block(&nodes, &config);
    let widths = right_border_widths(&lines);
    assert!(
        widths.windows(2).all(|window| window[0] == window[1]),
        "{widths:?}"
    );
}
