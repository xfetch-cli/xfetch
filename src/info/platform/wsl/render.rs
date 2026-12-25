use super::detect::{is_wsl, wsl_version, wslg_present};
use super::model::WslStyle;

/// Applies the configured WSL presentation to an OS string:
/// - `off`     → "Ubuntu 24.04 x86_64"            (no WSL mention)
/// - `minimal` → "Ubuntu 24.04 x86_64 (WSL)"
/// - `full`    → "Ubuntu 24.04 x86_64 (WSL 2, WSLg)"
///
/// No-op on non-WSL systems and when the style is `off`.
pub fn decorate_os(base: String, style: Option<&str>) -> String {
    let style = WslStyle::from_config(style);
    if style == WslStyle::Off || !is_wsl() {
        return base;
    }
    let detail = match style {
        WslStyle::Minimal => "WSL".to_string(),
        WslStyle::Full => {
            let mut parts = vec![wsl_version().unwrap_or("WSL").to_string()];
            if wslg_present() {
                parts.push("WSLg".to_string());
            }
            parts.join(", ")
        }
        WslStyle::Off => return base,
    };
    format!("{} ({})", base, detail)
}
