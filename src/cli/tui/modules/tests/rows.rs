use super::*;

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
