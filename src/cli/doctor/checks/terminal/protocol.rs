use crate::config::Config;

pub(crate) fn image_protocol(config: &Config) -> &'static str {
    if std::env::var_os("KITTY_WINDOW_ID").is_some() && config.logo_kitty.unwrap_or(true) {
        return "kitty graphics";
    }
    let term_program = std::env::var("TERM_PROGRAM").unwrap_or_default();
    let lc_terminal = std::env::var("LC_TERMINAL").unwrap_or_default();
    for value in [&term_program, &lc_terminal] {
        if value.contains("iTerm")
            || value.contains("WezTerm")
            || value.contains("mintty")
            || value.contains("rio")
            || value.contains("WarpTerminal")
        {
            return "iterm inline image";
        }
    }
    "half blocks"
}
