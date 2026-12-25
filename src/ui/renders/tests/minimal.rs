use super::super::*;
use crate::config::Config;
use crate::ui::nodes::RenderNode;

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
