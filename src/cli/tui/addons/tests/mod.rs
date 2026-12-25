use super::*;

fn item(name: &str, kind: &str) -> AddonItem {
    AddonItem {
        name: name.to_string(),
        kind: kind.to_string(),
        description: None,
    }
}

mod effects;
mod extensions;
mod layers;
mod logo_animation;
mod plugins;
mod values;
