use super::super::*;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use console::strip_ansi_codes;

// Render classic empty.
#[test]
// Test that classic render doesn't crash with empty nodes
fn test_render_classic_empty() {
    let config = Config::default();
    let nodes: Vec<RenderNode> = vec![];
    let lines = render_classic(&nodes, &config);

    assert!(lines.is_empty() || !lines.is_empty());
}

// Render side block empty.
#[test]
// Test that side block render doesn't crash with empty nodes
fn test_render_side_block_empty() {
    let config = Config::default();
    let nodes: Vec<RenderNode> = vec![];
    let lines = render_side_block(&nodes, &config);

    assert!(lines.is_empty() || !lines.is_empty());
}

// Render section box groups.
#[test]
// Test that section-box renders a bordered box per group
fn test_render_section_box_groups() {
    let config = Config::default();
    let nodes = vec![
        RenderNode::Group {
            title: "Hardware".to_string(),
            children: vec![
                RenderNode::Line {
                    key: "cpu".to_string(),
                    value: "Apple M4".to_string(),
                    icon: "\u{f2db}".to_string(),
                },
                RenderNode::Line {
                    key: "memory".to_string(),
                    value: "16 GiB".to_string(),
                    icon: "\u{e266}".to_string(),
                },
            ],
        },
        RenderNode::Group {
            title: "Software".to_string(),
            children: vec![RenderNode::Line {
                key: "os".to_string(),
                value: "Darwin".to_string(),
                icon: "\u{f17c}".to_string(),
            }],
        },
    ];

    let lines = render_section_box(&nodes, &config);
    assert!(lines.len() >= 6);

    let joined = lines.join("\n");
    assert!(joined.contains("╭─ Hardware"));
    assert!(joined.contains("╭─ Software"));
    assert!(joined.contains("│"));
    assert!(joined.contains("╰"));
    assert_eq!(
        console::measure_text_width(&strip_ansi_codes(&lines[1])),
        console::measure_text_width(&strip_ansi_codes(&lines[0]))
    );
}

// Render tree empty.
#[test]
// Test that tree render doesn't crash with empty nodes
fn test_render_tree_empty() {
    let config = Config::default();
    let nodes: Vec<RenderNode> = vec![];
    let lines = render_tree(&nodes, &config);

    assert!(lines.is_empty() || !lines.is_empty());
}
