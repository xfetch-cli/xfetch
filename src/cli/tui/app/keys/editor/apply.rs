//! Editor key handling and applying edited values.

use super::super::super::App;
use crate::cli::tui::fields::{AddonTarget, EditorTarget};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

impl App {
    pub(in crate::cli::tui::app::keys) fn handle_editor(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let Some(editor) = &mut self.editor else {
            return;
        };
        if ctrl {
            match key.code {
                KeyCode::Char('a') => editor.home(),
                KeyCode::Char('e') => editor.end(),
                KeyCode::Char('u') => editor.kill_to_start(),
                KeyCode::Char('w') => editor.delete_word_back(),
                KeyCode::Char('z') => editor.undo(),
                KeyCode::Char('y') => editor.redo(),
                _ => {}
            }
            return;
        }
        if alt {
            return;
        }
        match key.code {
            KeyCode::Enter => {
                let target = editor.target.clone();
                let buffer = editor.buffer.clone();
                match self.apply_editor(target, &buffer) {
                    Ok(status) => {
                        self.editor = None;
                        self.status = status;
                    }
                    Err(err) => {
                        self.status = format!("{err}; edit kept, esc cancels");
                    }
                }
            }
            KeyCode::Esc => {
                self.editor = None;
                self.status = "edit cancelled".to_string();
            }
            KeyCode::Backspace => editor.backspace(),
            KeyCode::Delete => editor.delete(),
            KeyCode::Left => editor.move_left(),
            KeyCode::Right => editor.move_right(),
            KeyCode::Home => editor.home(),
            KeyCode::End => editor.end(),
            KeyCode::Char(ch) if !ch.is_control() => editor.insert_char(ch),
            _ => {}
        }
    }

    fn apply_editor(&mut self, target: EditorTarget, buffer: &str) -> Result<String, String> {
        match target {
            EditorTarget::Style { module, field } => {
                self.style.set(&module, field, buffer);
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Advanced(field) => {
                self.draft.set_advanced_text(field, buffer)?;
                Ok(format!(
                    "{}: {}",
                    field.label(),
                    self.draft.advanced_text(field)
                ))
            }
            EditorTarget::Logo(field) => {
                self.draft.set_logo_text(field, buffer)?;
                Ok(format!(
                    "{}: {}",
                    field.label(),
                    self.draft.logo_text(field)
                ))
            }
            EditorTarget::CustomX(field) => {
                self.draft.set_custom_x_text(field, buffer)?;
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Addon {
                target,
                index,
                field,
            } => {
                match target {
                    AddonTarget::Plugin => self.addons.set_plugin_option(index, field, buffer)?,
                    AddonTarget::Effect => self.addons.set_effect_option(index, field, buffer)?,
                    AddonTarget::Extension => {
                        self.addons.set_extension_option(index, field, buffer)?
                    }
                    AddonTarget::Layer => {
                        return Err("layer fields use the layer editor".to_string());
                    }
                }
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Layer { index, field } => {
                self.addons.set_layer_option(index, field, buffer)?;
                Ok(format!(
                    "{}: updated (preview disabled for layer hooks)",
                    field.label()
                ))
            }
            EditorTarget::GroupTitle { path, create } => {
                let title = buffer.trim();
                if title.is_empty() {
                    return Err("group title must not be empty".to_string());
                }
                let changed = if create {
                    self.modules.create_group(&path, title.to_string())
                } else {
                    self.modules.rename_group(&path, title.to_string())
                };
                if !changed {
                    return Err("group changed on disk".to_string());
                }
                self.module_keys = self.modules.field_keys(&self.share_hide);
                Ok(format!("group: {title}"))
            }
        }
    }
}
