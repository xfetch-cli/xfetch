use super::*;

fn config(modules: Vec<ModuleConfig>) -> Config {
    Config {
        modules,
        ..Config::default()
    }
}

// Preview drops plugins and disabled modules.
#[test]
fn preview_drops_plugins_and_disabled_modules() {
    let plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Simple("plugin:weather".to_string()),
    ]));
    let preview = plan.preview_modules();
    assert_eq!(flatten(&preview), vec!["os"]);
}

// Save preserves plugins and groups.
#[test]
fn save_preserves_plugins_and_groups() {
    let plan = ModulePlan::new(&config(vec![ModuleConfig::Group {
        title: "System".to_string(),
        modules: vec![
            ModuleConfig::Simple("os".to_string()),
            ModuleConfig::Simple("plugin:weather".to_string()),
        ],
    }]));
    let saved = plan.save_modules();
    assert_eq!(flatten(&saved), vec!["os", "plugin:weather"]);
    assert!(matches!(&saved[0], ModuleConfig::Group { title, .. } if title == "System"));
}

// Toggling a disabled module adds it to save.
#[test]
fn toggling_a_disabled_module_adds_it_to_save() {
    let mut plan = ModulePlan::new(&config(vec![ModuleConfig::Simple("os".to_string())]));
    plan.toggle("os");
    plan.toggle("cpu");
    assert_eq!(flatten(&plan.preview_modules()), vec!["cpu"]);
    assert_eq!(flatten(&plan.save_modules()), vec!["cpu"]);
}
