use super::*;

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
