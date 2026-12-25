//! TUI state, key handling and the event loop.

mod keys;
mod lifecycle;
mod menu;
mod model;
mod render;
mod save;
mod state;

pub(crate) use model::App;
pub(super) use model::ConfirmAction;
pub(in crate::cli::tui::app) use model::ContextSnapshot;
