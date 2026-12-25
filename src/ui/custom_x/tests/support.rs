use super::super::*;

pub(super) fn sample_nodes() -> Vec<RenderNode> {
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
