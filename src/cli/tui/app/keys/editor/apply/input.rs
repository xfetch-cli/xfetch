//! Editor key handling.

use crate::cli::tui::app::App;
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
}
