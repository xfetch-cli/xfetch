pub(super) const TUI_HELP: &str = "\
Interactive configuration editor with live preview.

Usage: xfetch --tui [OPTIONS]

Options:
  -c, --config <CONFIG>  Use a custom config file
  -h, --help             Print help

Key bindings:
  q, Ctrl-C         Quit (asks before discarding changes)
  s                 Save the current config or route
  r                 Re-probe the system and refresh the preview
  /                 Filter the current list
  :, Ctrl-P         Open the command palette
  ?                 Toggle the help overlay
  esc               Back one level or clear the filter
  Up/Down, j/k      Move the selection
  PgUp/PgDn         Move by page
  Home/End          Jump to first/last row
  enter             Open, edit or describe the selection
  space, Right      Toggle a module, addon or hook
  Left/Right        Change the selected value
  J/K               Reorder the selected module
  g, e, i, o        Group, rename, indent or outdent modules
  h                 Toggle the module in share_hide
  d                 Describe the selected command or layer
";

pub(super) const SHARE_HELP: &str = "\
Print a plain report for sharing, hiding sensitive modules.

Usage: xfetch --share [OPTIONS]

Options:
      --share            Print a plain report with sensitive modules hidden
      --json             Emit machine-readable JSON
  -c, --config <CONFIG>  Use a custom config file
  -h, --help             Print help
";
