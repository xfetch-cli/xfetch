//! Terminal lifecycle, event loop and panic-safe restore.

use crate::cli::tui::app::App;
use crate::cli::tui::platform::TerminalSession;
use crossterm::event::{self, Event, KeyEventKind};
use std::io;

impl App {
    pub(crate) fn run(&mut self) -> io::Result<()> {
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            crate::cli::tui::platform::restore_terminal();
            default_hook(info);
        }));
        let mut session = TerminalSession::enter()?;
        let result = self.event_loop();
        session.restore();
        let _ = std::panic::take_hook();
        result
    }

    fn event_loop(&mut self) -> io::Result<()> {
        loop {
            self.draw()?;
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if self.handle_key(key)? {
                        break;
                    }
                }
                Event::Paste(text) => self.handle_paste(&text),
                _ => {}
            }
        }
        Ok(())
    }
}
