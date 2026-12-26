use super::*;

// Layer hooks, args and timeout are draft-editable and offered to save.
#[test]
fn layer_hooks_and_options_round_trip() {
    let base = Config::default();
    let mut state = AddonState::new(&base);
    state.layers.clear();
    state.layers.push(item("dev", "layer"));
    let index = 0;
    assert_eq!(state.layer_option(index, LayerField::PreFetch), "off");
    state
        .toggle_layer_field(index, LayerField::PreFetch)
        .unwrap();
    assert_eq!(state.layer_option(index, LayerField::PreFetch), "on");
    state
        .set_layer_option(index, LayerField::Args, r#"{"mode":"x"}"#)
        .unwrap();
    state
        .set_layer_option(index, LayerField::TimeoutSecs, "12")
        .unwrap();
    let extras = state.extras(&base);
    let layers = extras
        .iter()
        .find(|(key, _)| *key == "layers")
        .map(|(_, value)| value.clone())
        .expect("layers extra");
    assert_eq!(layers[0]["layer"], "dev");
    assert_eq!(layers[0]["hooks"][0], "pre_fetch");
    assert_eq!(layers[0]["timeout_secs"], 12);
    state
        .toggle_layer_field(index, LayerField::PreFetch)
        .unwrap();
    state.set_layer_option(index, LayerField::Args, "").unwrap();
    state
        .set_layer_option(index, LayerField::TimeoutSecs, "")
        .unwrap();
    assert!(state.layer_configs.is_empty());
}
