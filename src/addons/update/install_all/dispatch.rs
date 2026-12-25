use crate::addons::model::AddonKind;

pub(crate) fn install_one(
    kind: AddonKind,
    source: &str,
    repo: Option<&str>,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    match kind {
        AddonKind::Plugin => crate::plugins::install_plugin(source, repo, sha256, reference),
        AddonKind::Effect => crate::effects::install_effect(source, repo, sha256, reference),
        AddonKind::Extension => {
            crate::extensions::install_extension(source, repo, sha256, reference)
        }
        AddonKind::Command => crate::commands::install_command(source, repo, sha256, reference),
        AddonKind::Layer => crate::layers::install_layer(source, repo, sha256),
    }
}
