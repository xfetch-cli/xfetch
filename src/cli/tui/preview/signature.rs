use crate::config::Config;

pub(super) fn logo_signature(config: &Config) -> String {
    let mtime = |path: &Option<String>| {
        path.as_deref()
            .and_then(|path| std::fs::metadata(crate::ui::expand_path(path)).ok())
            .and_then(|meta| meta.modified().ok())
            .map(|time| format!("{time:?}"))
            .unwrap_or_default()
    };
    let frames_mtime = config
        .logo_animation
        .as_ref()
        .and_then(|animation| animation.frames_path.as_ref())
        .map(|paths| match paths {
            crate::config::FramePaths::Single(path) => mtime(&Some(path.clone())),
            crate::config::FramePaths::Multiple(paths) => paths
                .iter()
                .map(|path| mtime(&Some(path.clone())))
                .collect::<Vec<_>>()
                .join(","),
        })
        .unwrap_or_default();
    format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}",
        config.logo_path,
        config.ascii,
        config.logo_type,
        config.logo_width,
        config.logo_height,
        config.logo_padding,
        config.logo_color,
        config.logo_colors,
        config.show_colors,
        config
            .logo_animation
            .as_ref()
            .and_then(|animation| animation.frames_path.as_ref()),
        mtime(&config.logo_path),
        mtime(&config.ascii),
        frames_mtime,
    )
}
