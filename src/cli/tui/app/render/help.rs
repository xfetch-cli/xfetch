//! Inline help text and help screen lines.

use crate::cli::tui::app::App;
use crate::cli::tui::draw;
use crate::cli::tui::fields::Menu;

const HELP_MAIN: &str = " ↑/↓ move  ←/→ change  enter open  space toggle  / filter  : palette  ? help  s save  r refresh ";
const HELP_MENU: &str =
    " ↑/↓ move  space toggle  enter open  / filter  ? help  s save  esc/← back ";
const HELP_MODULES: &str =
    " space toggle  enter style  J/K reorder  g group  i in  o out  e rename/dissolve  h share ";
const HELP_DETAIL: &str =
    " ↑/↓ field  ←/→ change  enter edit  space toggle  ? help  s save  esc back ";
const HELP_EDITOR: &str =
    " type  ←/→ home/end  ctrl-a/e/u/w  ctrl-z/y undo/redo  enter save  esc cancel ";

impl App {
    pub(super) fn help_lines(&self, width: usize) -> Vec<String> {
        let lines = [
            "== Global ==",
            "  q / Ctrl-C  quit (asks before discarding changes)   s save   r refresh",
            "  / filter   : or Ctrl-P palette   ? help   esc back (← on lists) or clear filter",
            "  ↑/↓ j/k move   PgUp/PgDn page   Home/End first/last",
            "== Menus ==",
            "  enter open/edit   space/→ toggle   ←/→ change   h share in Modules/Share",
            "  J/K reorder   g/e/i/o group/rename/indent/outdent   d describe command/layer",
            "== Text editor ==",
            "  ←/→ Home/End move   Backspace/Del delete   Ctrl-A/E start/end",
            "  Ctrl-U / Ctrl-W kill line / word   Ctrl-Z / Ctrl-Y undo/redo",
            "  paste inserts text without submitting   enter apply   esc cancel",
            "== Addons ==",
            "  plugin:<name> modules show [plugin]; toggles stay synced with activation",
            "  Layers: enter edits pre_fetch/post_render hooks, args and timeout",
            "  preview_addons runs info plugins; effects, providers and animations stay off",
        ];
        lines
            .iter()
            .map(|line| draw::fit_plain(line, width))
            .collect()
    }

    pub(super) fn help_text(&self) -> &'static str {
        if self.show_help {
            " ? or esc closes help "
        } else if self.palette {
            " type to filter   ↑/↓ move   enter run   esc cancel "
        } else if self.editor.is_some() {
            HELP_EDITOR
        } else if self.filter_edit {
            " type to filter   enter apply   backspace delete   esc clear "
        } else if self.menu == Menu::ModuleDetail || self.menu == Menu::LayerDetail {
            HELP_DETAIL
        } else if self.menu == Menu::Modules {
            HELP_MODULES
        } else if self.menu == Menu::Main {
            HELP_MAIN
        } else if self.menu == Menu::PluginDetail
            || self.menu == Menu::EffectDetail
            || self.menu == Menu::ExtensionDetail
            || self.menu == Menu::Logo
            || self.menu == Menu::Advanced
            || self.menu == Menu::CustomX
        {
            HELP_DETAIL
        } else {
            HELP_MENU
        }
    }
}
