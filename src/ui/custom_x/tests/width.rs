use super::super::*;
use super::support::sample_nodes;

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
