use super::*;

// Logo animation plugins edit style, duration, fps, loop and timeout.
#[test]
fn logo_animation_options_round_trip() {
    let mut state = AddonState::new(&Config::default());
    let plugin = item("animate", "logo_animation");
    state.plugins.push(plugin.clone());
    state.toggle_plugin(&plugin);
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "animate")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Style, "wave")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::DurationMs, "1200")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::Fps, "24")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::TimeoutSecs, "5")
        .unwrap();
    state.toggle_plugin_option(index, AddonField::Loop).unwrap();
    let config = state.logo_animation.as_ref().unwrap();
    assert_eq!(config.style.as_deref(), Some("wave"));
    assert_eq!(config.duration_ms, Some(1200));
    assert_eq!(config.fps, Some(24));
    assert_eq!(config.timeout_secs, Some(5));
    assert_eq!(config.loop_enabled, Some(true));
}

// Logo animation frames_path round-trips as a single path or array.
#[test]
fn logo_animation_frames_path_round_trip() {
    let mut state = AddonState::new(&Config::default());
    let plugin = item("animate", "logo_animation");
    state.plugins.push(plugin.clone());
    state.toggle_plugin(&plugin);
    let index = state
        .plugins
        .iter()
        .position(|item| item.name == "animate")
        .unwrap();
    state
        .set_plugin_option(index, AddonField::FramesPath, "/tmp/frames.txt")
        .unwrap();
    assert_eq!(
        state.plugin_option(index, AddonField::FramesPath),
        "/tmp/frames.txt"
    );
    state
        .set_plugin_option(index, AddonField::FramesPath, r#"["/a","/b"]"#)
        .unwrap();
    assert_eq!(
        state
            .logo_animation
            .as_ref()
            .and_then(|a| a.frames_path.as_ref()),
        Some(&FramePaths::Multiple(vec![
            "/a".to_string(),
            "/b".to_string()
        ]))
    );
    state
        .set_plugin_option(index, AddonField::FramesPath, "")
        .unwrap();
    assert!(
        state
            .logo_animation
            .as_ref()
            .and_then(|a| a.frames_path.as_ref())
            .is_none()
    );
}
