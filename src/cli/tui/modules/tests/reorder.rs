use super::*;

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
