#![allow(clippy::field_reassign_with_default)]

use super::*;

fn sample_nodes() -> Vec<RenderNode> {
    vec![
        RenderNode::Group {
            title: "Hardware".to_string(),
            children: vec![
                RenderNode::Line {
                    key: "cpu".to_string(),
                    value: "Example CPU".to_string(),
                    icon: "\u{f2db}".to_string(),
                },
                RenderNode::Line {
                    key: "memory".to_string(),
                    value: "8 GiB".to_string(),
                    icon: "\u{e266}".to_string(),
                },
            ],
        },
        RenderNode::Group {
            title: "Software".to_string(),
            children: vec![RenderNode::Line {
                key: "os".to_string(),
                value: "ExampleOS".to_string(),
                icon: "\u{f17c}".to_string(),
            }],
        },
    ]
}

// Render template fill reaches width.
#[test]
fn test_render_template_fill_reaches_width() {
    let s = render_template("╭─ {title}{fill}╮", "Hardware", "─", 30);
    assert_eq!(visual_len(&s), 30);
    assert!(s.starts_with("╭─ Hardware"));
    assert!(s.ends_with("╮"));
}

// Render template short without fill extends.
#[test]
fn test_render_template_short_without_fill_extends() {
    let s = render_template("── {title} ──", "Hardware", "─", 25);
    assert_eq!(visual_len(&s), 25);
}

// Render custom x structure.
#[test]
fn test_render_custom_x_structure() {
    let config = Config::default();
    let lines = render_custom_x(&sample_nodes(), &config, None);
    assert!(lines.len() >= 5);
    let joined = lines.join("\n");
    assert!(joined.contains("╭"));
    assert!(joined.contains("╰"));
    assert!(joined.contains("Hardware"));
    assert!(joined.contains("Software"));
    assert!(joined.contains("Example CPU"));
    assert_eq!(visual_len(&lines[0]), visual_len(&lines[lines.len() - 1]));
}

// Render custom x literal top.
#[test]
fn test_render_custom_x_literal_top() {
    let mut config = Config::default();
    config.custom_x = Some(CustomX {
        top: Some("-----mifetch{fill}|".to_string()),
        bottom: Some("|{fill}-----".to_string()),
        left: Some("|".to_string()),
        right: Some("|".to_string()),
        ..CustomX::default()
    });
    let lines = render_custom_x(&sample_nodes(), &config, None);
    assert!(lines[0].starts_with("-----mifetch"));
    assert!(lines[0].ends_with('|'));
    assert!(lines[lines.len() - 1].starts_with('|'));
    assert_eq!(visual_len(&lines[0]), visual_len(&lines[lines.len() - 1]));
}

// Render custom x width full stretches.
#[test]
fn test_render_custom_x_width_full_stretches() {
    let mut config = Config::default();
    config.custom_x = Some(CustomX {
        width: Some(CustomXWidth::Mode("full".to_string())),
        ..CustomX::default()
    });
    let lines = render_custom_x(&sample_nodes(), &config, Some(100));
    for line in &lines {
        assert_eq!(visual_len(line), 98);
    }
}

// Render custom x width full no margin.
#[test]
fn test_render_custom_x_width_full_no_margin() {
    let mut config = Config::default();
    config.custom_x = Some(CustomX {
        width: Some(CustomXWidth::Mode("full".to_string())),
        full_margin: Some(0),
        ..CustomX::default()
    });
    let lines = render_custom_x(&sample_nodes(), &config, Some(100));
    for line in &lines {
        assert_eq!(visual_len(line), 100);
    }
}

// Render custom x width fixed.
#[test]
fn test_render_custom_x_width_fixed() {
    let mut config = Config::default();
    config.custom_x = Some(CustomX {
        width: Some(CustomXWidth::Fixed(60)),
        ..CustomX::default()
    });
    let lines = render_custom_x(&sample_nodes(), &config, None);
    for line in &lines {
        assert_eq!(visual_len(line), 60);
    }
}

// Render custom x module boxes.
#[test]
fn test_render_custom_x_module_boxes() {
    let mut config = Config::default();
    config.custom_x = Some(CustomX {
        module_top: Some("╠{fill}╣".to_string()),
        module_bottom: Some("╠{fill}╣".to_string()),
        ..CustomX::default()
    });
    let lines = render_custom_x(&sample_nodes(), &config, None);
    let joined = lines.join("\n");
    assert!(joined.matches("╠").count() >= 6);
    assert!(joined.contains("Example CPU"));
    for line in &lines {
        assert_eq!(visual_len(line), visual_len(&lines[0]));
    }
}
