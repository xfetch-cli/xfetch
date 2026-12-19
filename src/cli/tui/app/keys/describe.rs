//! Describing commands and layers.

use super::super::App;

impl App {
    pub(super) fn describe_layer(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.layers.get(selected).cloned() else {
            return;
        };
        self.status = match crate::layers::describe_layer(&item.name) {
            Ok(description) => {
                let hooks = if description.hooks.is_empty() {
                    "none".to_string()
                } else {
                    description.hooks.join(", ")
                };
                let commands = if description.commands.is_empty() {
                    item.name.clone()
                } else {
                    description
                        .commands
                        .iter()
                        .map(|command| command.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                format!(
                    "{} {}: {} (commands: {}; hooks: {})",
                    description.name, description.version, description.description, commands, hooks
                )
            }
            Err(err) => format!("{}: {}", item.name, err),
        };
    }

    pub(super) fn describe_command(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.commands.get(selected).cloned() else {
            return;
        };
        self.status = match crate::commands::describe_command(&item.name) {
            Ok(description) if !description.description.is_empty() => {
                let version = if description.version.is_empty() {
                    String::new()
                } else {
                    format!(" {}", description.version)
                };
                format!(
                    "{}{version}: {} (describe; usage: {})",
                    description.name,
                    description.description,
                    if description.usage.is_empty() {
                        item.name.as_str()
                    } else {
                        description.usage.as_str()
                    }
                )
            }
            Ok(_) => match item.description {
                Some(description) if !description.is_empty() => {
                    format!("{}: {description}", item.name)
                }
                _ => format!("{}: describe returned no description", item.name),
            },
            Err(err) => match item.description {
                Some(description) if !description.is_empty() => {
                    format!("{}: {description} (describe failed: {err})", item.name)
                }
                _ => format!("{}: describe failed: {err}", item.name),
            },
        };
    }
}
