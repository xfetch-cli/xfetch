/// Transport used to hand the raw RGBA pixels to Kitty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KittyTransfer {
    /// Pixels are base64-encoded inside the graphics escape (default).
    Inline,
    /// Pixels are written to a temp file and only its path is sent.
    File,
}

impl KittyTransfer {
    pub(crate) fn from_config(value: Option<&str>) -> Self {
        match value {
            Some("file") => Self::File,
            _ => Self::Inline,
        }
    }
}
