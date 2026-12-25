/// The four installable addon families supported by the core.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonKind {
    Plugin,
    Effect,
    Extension,
    Command,
    Layer,
}

impl AddonKind {
    /// Singular label used in messages.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Plugin => "plugin",
            Self::Effect => "effect",
            Self::Extension => "extension",
            Self::Command => "command",
            Self::Layer => "layer",
        }
    }

    /// Plural label used in list headers.
    pub const fn plural_label(self) -> &'static str {
        match self {
            Self::Plugin => "plugins",
            Self::Effect => "effects",
            Self::Extension => "extensions",
            Self::Command => "commands",
            Self::Layer => "layers",
        }
    }

    /// Installed binary prefix (`xfetch-plugin-`, ...).
    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Plugin => "xfetch-plugin-",
            Self::Effect => "xfetch-effect-",
            Self::Extension => "xfetch-extension-",
            Self::Command => "xfetch-command-",
            Self::Layer => "xfetch-layer-",
        }
    }
}
