use super::*;

fn config(modules: Vec<ModuleConfig>) -> Config {
    Config {
        modules,
        ..Config::default()
    }
}

fn simple(keys: &[&str]) -> Vec<ModuleConfig> {
    keys.iter()
        .map(|key| ModuleConfig::Simple((*key).to_string()))
        .collect()
}

// Preview drops plugins and disabled modules.
#[test]
fn preview_drops_plugins_and_disabled_modules() {
    let plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Simple("plugin:weather".to_string()),
    ]));
    let preview = plan.preview_modules_with_plugins(false);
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
    assert_eq!(
        flatten(&plan.preview_modules_with_plugins(false)),
        vec!["cpu"]
    );
    assert_eq!(flatten(&plan.save_modules()), vec!["cpu"]);
}

// Modules can be reordered without changing their enabled state.
#[test]
fn modules_reorder_within_top_level() {
    let mut plan = ModulePlan::new(&config(simple(&["os", "cpu", "memory"])));
    assert!(plan.move_down(&[0]));
    assert_eq!(flatten(&plan.save_modules()), vec!["cpu", "os", "memory"]);
    assert_eq!(
        flatten(&plan.preview_modules_with_plugins(false)),
        vec!["cpu", "os", "memory"]
    );
    assert!(plan.move_up(&[2]));
    assert_eq!(flatten(&plan.save_modules()), vec!["cpu", "memory", "os"]);
}

// Rows expose group structure with stable paths.
#[test]
fn rows_expose_groups_and_depth() {
    let plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Group {
            title: "Hardware".to_string(),
            modules: simple(&["cpu", "memory"]),
        },
    ]));
    let rows = plan.rows();
    assert!(rows.len() >= 4);
    assert!(rows[1].is_group());
    assert_eq!(rows[1].title.as_deref(), Some("Hardware"));
    assert_eq!(rows[1].path, vec![1]);
    assert_eq!(rows[2].key.as_deref(), Some("cpu"));
    assert_eq!(rows[2].path, vec![1, 0]);
    assert_eq!(rows[2].depth, 1);
}

// A module can be wrapped in a new group and the group renamed.
#[test]
fn create_and_rename_group() {
    let mut plan = ModulePlan::new(&config(simple(&["os", "cpu"])));
    assert!(plan.create_group(&[1], "System".to_string()));
    let saved = plan.save_modules();
    assert_eq!(flatten(&saved), vec!["os", "cpu"]);
    assert!(matches!(&saved[1], ModuleConfig::Group { title, .. } if title == "System"));
    assert!(plan.rename_group(&[1], "Hardware".to_string()));
    let saved = plan.save_modules();
    assert!(matches!(&saved[1], ModuleConfig::Group { title, .. } if title == "Hardware"));
}

// Indenting joins the previous sibling group; outdenting leaves it.
#[test]
fn indent_and_outdent_between_groups() {
    let mut plan = ModulePlan::new(&config(vec![
        ModuleConfig::Group {
            title: "Hardware".to_string(),
            modules: simple(&["cpu"]),
        },
        ModuleConfig::Simple("memory".to_string()),
    ]));
    assert!(plan.indent(&[1]));
    let saved = plan.save_modules();
    assert_eq!(flatten(&saved), vec!["cpu", "memory"]);
    assert!(matches!(&saved[0], ModuleConfig::Group { modules, .. } if modules.len() == 2));
    assert!(plan.outdent(&[0, 1]));
    let saved = plan.save_modules();
    assert_eq!(flatten(&saved), vec!["cpu", "memory"]);
    assert!(matches!(&saved[0], ModuleConfig::Group { modules, .. } if modules.len() == 1));
    assert!(matches!(&saved[1], ModuleConfig::Simple(key) if key == "memory"));
}

// Dissolving a group lifts its children in place.
#[test]
fn dissolve_group_lifts_children() {
    let mut plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Group {
            title: "Hardware".to_string(),
            modules: simple(&["cpu", "memory"]),
        },
    ]));
    assert!(plan.dissolve_group(&[1]));
    assert_eq!(flatten(&plan.save_modules()), vec!["os", "cpu", "memory"]);
    assert!(!plan.dissolve_group(&[0]));
}

// Moving through a group boundary outdents the module.
#[test]
fn moving_up_from_a_group_outdents() {
    let mut plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Group {
            title: "Hardware".to_string(),
            modules: simple(&["cpu"]),
        },
    ]));
    assert!(plan.move_up(&[1, 0]));
    let saved = plan.save_modules();
    assert_eq!(flatten(&saved), vec!["os", "cpu"]);
    assert!(matches!(&saved[0], ModuleConfig::Simple(key) if key == "os"));
    assert!(matches!(&saved[1], ModuleConfig::Simple(key) if key == "cpu"));
}

// Plugin modules are only included when addon preview is explicitly on.
#[test]
fn preview_can_include_plugin_modules() {
    let plan = ModulePlan::new(&config(vec![
        ModuleConfig::Simple("os".to_string()),
        ModuleConfig::Simple("plugin:weather".to_string()),
    ]));
    assert_eq!(
        flatten(&plan.preview_modules_with_plugins(false)),
        vec!["os"]
    );
    assert_eq!(
        flatten(&plan.preview_modules_with_plugins(true)),
        vec!["os", "plugin:weather"]
    );
}

// Plugin modules are listed as rows and toggled through the same plan.
#[test]
fn plugin_modules_are_rows_and_toggle_together() {
    let mut plan = ModulePlan::new(&config(vec![ModuleConfig::Simple(
        "plugin:weather".to_string(),
    )]));
    let rows = plan.rows();
    assert!(
        rows.iter()
            .any(|row| row.key.as_deref() == Some("plugin:weather"))
    );
    plan.toggle("plugin:weather");
    assert!(!plan.is_enabled("plugin:weather"));
    assert!(!plan.is_plugin_enabled("plugin:weather"));
    assert!(plan.save_modules().is_empty());
    plan.toggle("plugin:weather");
    assert!(plan.is_plugin_enabled("plugin:weather"));
    assert_eq!(plan.save_modules().len(), 1);
}
