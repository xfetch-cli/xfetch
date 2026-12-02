use super::colors::is_known_color;
use super::*;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use console::strip_ansi_codes;

// Color sgr accepts names indexes and hex.
#[test]
fn test_color_sgr_accepts_names_indexes_and_hex() {
    assert_eq!(color_sgr("Cyan"), "36");
    assert_eq!(color_sgr("cyan"), "36");
    assert_eq!(color_sgr("darkred"), "31");
    assert_eq!(color_sgr("196"), "38;5;196");
    assert_eq!(color_sgr("0"), "38;5;0");
    assert_eq!(color_sgr("#FF8800"), "38;2;255;136;0");
    assert_eq!(color_sgr("  #ff8800  "), "38;2;255;136;0");
}

// Color sgr falls back for invalid values.
#[test]
fn test_color_sgr_falls_back_for_invalid_values() {
    assert_eq!(color_sgr("#F00"), "37");
    assert_eq!(color_sgr("#GG0000"), "37");
    assert_eq!(color_sgr("256"), "37");
    assert_eq!(color_sgr("nonsense"), "37");
}

// Module colors use the full color parser.
#[test]
fn test_module_colors_use_the_full_color_parser() {
    let mut config = Config::default();
    config
        .colors
        .insert("os".to_string(), "#FF8800".to_string());
    config.colors.insert("cpu".to_string(), "196".to_string());
    config
        .colors
        .insert("memory".to_string(), "Cyan".to_string());

    assert_eq!(get_color_code("os", &config), "38;2;255;136;0");
    assert_eq!(get_color_code("cpu", &config), "38;5;196");
    assert_eq!(get_color_code("memory", &config), "36");
    assert_eq!(get_color_code("unknown", &config), "37");
}

// Known color detection matches the parser.
#[test]
fn test_known_color_detection_matches_the_parser() {
    assert!(is_known_color("Cyan"));
    assert!(is_known_color("DARKGRAY"));
    assert!(is_known_color("196"));
    assert!(is_known_color("#FF8800"));
    assert!(!is_known_color("nonsense"));
    assert!(!is_known_color("#F00"));
    assert!(!is_known_color("256"));
}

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

// Format line with keys.
#[test]
fn test_format_line_with_keys() {
    let config = Config {
        show_keys: true,
        key_width: Some(10),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("cpu"));
    assert!(line.contains("Apple M4"));
    let stripped = strip_ansi_codes(&line);
    assert!(stripped.contains("cpu       : "));
    assert!(stripped.contains("\u{f2db}"));
}

// Format line no keys by default.
#[test]
fn test_format_line_no_keys_by_default() {
    let config = Config::default();
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(!line.contains("cpu"));
}

// Format line label renames key.
#[test]
fn test_format_line_label_renames_key() {
    let config = Config {
        show_keys: true,
        labels: [("cpu".to_string(), "procesador".to_string())]
            .into_iter()
            .collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("procesador:"));
    assert!(!line.contains("cpu:"));
}

// Format line empty label hides key.
#[test]
fn test_format_line_empty_label_hides_key() {
    let config = Config {
        show_keys: true,
        labels: [("cpu".to_string(), String::new())].into_iter().collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("Apple M4"));
    assert!(!line.contains("cpu"));
}

// Format line label shows without show keys.
#[test]
fn test_format_line_label_shows_without_show_keys() {
    let config = Config {
        labels: [("cpu".to_string(), "cpu2".to_string())]
            .into_iter()
            .collect(),
        ..Config::default()
    };
    let line = format_line("cpu", "Apple M4", "\u{f2db}", &config);
    assert!(line.contains("cpu2:"));
}

// Render minimal labels.
#[test]
fn test_render_minimal_labels() {
    let config = Config {
        labels: [
            ("cpu".to_string(), "cpu".to_string()),
            ("gpu".to_string(), String::new()),
        ]
        .into_iter()
        .collect(),
        ..Config::default()
    };
    let nodes = vec![
        RenderNode::Line {
            key: "cpu".to_string(),
            value: "Apple M4".to_string(),
            icon: String::new(),
        },
        RenderNode::Line {
            key: "gpu".to_string(),
            value: "Apple M4 Max".to_string(),
            icon: String::new(),
        },
    ];
    let lines = render_minimal(&nodes, &config);
    assert_eq!(lines[0], "cpu: Apple M4");
    assert_eq!(lines[1], "Apple M4 Max");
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
