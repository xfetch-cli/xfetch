use super::super::push;
use super::capabilities::{check_size, check_stdout};
use super::image_protocol;
use super::logo::check_logo;
use crate::cli::doctor::report::Status;
use crate::config::Config;
use crate::ui;

pub(crate) fn check_terminal(checks: &mut Vec<crate::cli::doctor::Check>, config: &Config) {
    check_stdout(checks);
    let width = check_size(checks);

    let protocol = image_protocol(config);
    push(checks, "terminal", "image protocol", Status::Ok, protocol);

    let diagnostics = ui::logo_diagnostics(config, width);
    check_logo(checks, config, &diagnostics);
}
