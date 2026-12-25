//! Theme list discovery for the theme picker.

use crate::cli::tui::app::App;
use crate::themes;

impl App {
    pub(in crate::cli::tui::app) fn theme_choices(&self) -> Vec<String> {
        let mut choices: Vec<String> = themes::list_themes()
            .unwrap_or_default()
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        if let Some(current) = &self.theme
            && !choices.contains(current)
        {
            choices.push(current.clone());
        }
        choices
    }
}
