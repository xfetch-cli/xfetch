use super::*;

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
