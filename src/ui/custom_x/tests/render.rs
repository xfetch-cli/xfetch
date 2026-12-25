use super::super::*;
use super::support::sample_nodes;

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
