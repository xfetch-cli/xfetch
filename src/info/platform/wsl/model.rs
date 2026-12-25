#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WslStyle {
    #[default]
    Minimal,
    Off,
    Full,
}

impl WslStyle {
    pub fn from_config(value: Option<&str>) -> Self {
        match value {
            Some("off") => Self::Off,
            Some("full") => Self::Full,
            _ => Self::Minimal,
        }
    }
}
