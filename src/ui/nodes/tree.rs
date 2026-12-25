use crate::config::{Config, ModuleConfig};
use crate::info::Info;
use crate::info::format::{format_gpu_list, format_packages, format_value};

use super::palette::format_palette;
use super::plugin::extract_plugin_icon_and_value;
use super::value::{PALETTE_KEY, get_module_value};

const DEFAULT_PALETTE_ICON: &str = "";
pub const DEFAULT_MODULE_ICON: &str = "●";

#[derive(Debug)]
pub enum RenderNode {
    Line {
        key: String,
        value: String,
        icon: String,
    },
    Group {
        title: String,
        children: Vec<RenderNode>,
    },
}

pub fn prepare_render_tree(
    info: &Info,
    modules: &[ModuleConfig],
    config: &Config,
) -> Vec<RenderNode> {
    let mut nodes = Vec::new();
    for module in modules {
        match module {
            ModuleConfig::Simple(key) => {
                if key == PALETTE_KEY {
                    let val = format_palette(config);
                    let icon = config
                        .icons
                        .get(key)
                        .cloned()
                        .unwrap_or_else(|| DEFAULT_PALETTE_ICON.to_string());
                    nodes.push(RenderNode::Line {
                        key: key.clone(),
                        value: format_value(key, &val, &config.formats),
                        icon,
                    });
                } else if key.starts_with("plugin:") {
                    if let Some(lines) = info.plugin_info.get(key) {
                        for line in lines {
                            let trimmed = line.trim().to_string();
                            let (icon, value) = extract_plugin_icon_and_value(&trimmed);
                            nodes.push(RenderNode::Line {
                                key: key.clone(),
                                value,
                                icon,
                            });
                        }
                    }
                } else {
                    let val = get_module_value(info, key);
                    if let Some(v) = val {
                        let formatted = match key.as_str() {
                            "gpu" if !info.gpu.is_empty() => {
                                format_gpu_list(&info.gpu, &config.formats)
                            }
                            "packages" => {
                                format_packages(&v, &info.packages_breakdown, &config.formats)
                            }
                            _ => format_value(key, &v, &config.formats),
                        };
                        let icon = config
                            .icons
                            .get(key)
                            .cloned()
                            .unwrap_or_else(|| DEFAULT_MODULE_ICON.to_string());
                        nodes.push(RenderNode::Line {
                            key: key.clone(),
                            value: formatted,
                            icon,
                        });
                    }
                }
            }
            ModuleConfig::Group { title, modules } => {
                let children = prepare_render_tree(info, modules, config);
                if !children.is_empty() {
                    nodes.push(RenderNode::Group {
                        title: title.clone(),
                        children,
                    });
                }
            }
        }
    }
    nodes
}
