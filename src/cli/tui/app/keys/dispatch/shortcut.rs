//! Menu shortcut letter handling.

use crate::cli::tui::app::App;
use crate::cli::tui::fields::{AddonTarget, Menu};

impl App {
    pub(super) fn handle_shortcut_key(&mut self, ch: char) {
        match ch {
            'h' => {
                if matches!(self.menu, Menu::Modules | Menu::Share) {
                    self.toggle_share_selected();
                } else {
                    self.status = "open modules or share to edit visibility".to_string();
                }
            }
            'J' => {
                if self.menu == Menu::Modules {
                    self.move_module(1);
                }
            }
            'K' => {
                if self.menu == Menu::Modules {
                    self.move_module(-1);
                }
            }
            'g' => {
                if self.menu == Menu::Modules {
                    self.create_group_from_selected();
                }
            }
            'e' => match self.menu {
                Menu::Modules => self.rename_selected_group(),
                Menu::Extensions => self.open_addon_detail(AddonTarget::Extension),
                _ => {}
            },
            'i' => {
                if self.menu == Menu::Modules {
                    self.indent_selected();
                }
            }
            'o' => {
                if self.menu == Menu::Modules {
                    self.outdent_or_dissolve_selected();
                }
            }
            'd' => {
                if self.menu == Menu::Commands {
                    self.describe_command();
                } else if self.menu == Menu::Layers {
                    self.describe_layer();
                }
            }
            's' => self.save(),
            'r' => self.refresh(),
            _ => {}
        }
    }
}
