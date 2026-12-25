//! Theme cycling and effective visual recalculation.

use crate::cli::tui::app::App;
use crate::cli::tui::app::menu;
use crate::config::apply_theme_to_config;

impl App {
    pub(super) fn adjust_theme(&mut self, delta: isize) {
        let mut choices: Vec<Option<String>> = vec![None];
        for name in self.theme_choices() {
            if !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(&name))
            {
                choices.push(Some(name));
            }
        }
        if let Some(current) = &self.theme
            && !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(current))
        {
            choices.push(Some(current.clone()));
        }
        let index = choices.iter().position(|choice| choice == &self.theme);
        let len = choices.len() as isize;
        let next = match index {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None if delta < 0 => (len - 1) as usize,
            None => 0,
        };
        self.theme = choices[next].clone();
        self.theme_touched = true;
        let mut effective = self.base.clone();
        apply_theme_to_config(&mut effective, self.theme.as_deref());
        if let Some(layout) = effective.layout {
            self.layout = layout;
        } else {
            self.layout = self
                .base
                .layout
                .clone()
                .unwrap_or_else(|| "default".to_string());
        }
        self.show_colors = effective.show_colors;
        self.status = format!("theme: {}", menu::theme_label(&self.theme));
    }
}
