use super::*;
use std::collections::BTreeMap;

fn context() -> Context {
    let mut values = BTreeMap::new();
    values.insert("os".to_string(), Value::Text("Arch Linux".to_string()));
    values.insert("empty".to_string(), Value::Text(String::new()));
    values.insert(
        "gpu".to_string(),
        Value::List(vec!["GPU A".to_string(), "GPU B".to_string()]),
    );
    Context::new(values)
}

// Variables and filters.
#[test]
fn variables_and_filters() {
    let context = context();
    assert_eq!(render("{{os}}", &context), "Arch Linux");
    assert_eq!(render("{{os|upper}}", &context), "ARCH LINUX");
    assert_eq!(render("{{os|lower}}", &context), "arch linux");
    assert_eq!(
        render("{{empty|default:\"fallback\"}}", &context),
        "fallback"
    );
    assert_eq!(render("{{gpu|count}}", &context), "2");
    assert_eq!(render("{{gpu|join:\" / \"}}", &context), "GPU A / GPU B");
}

// Conditionals.
#[test]
fn conditionals() {
    let context = context();
    assert_eq!(render("{{#if os}}yes{{else}}no{{/if}}", &context), "yes");
    assert_eq!(render("{{#if empty}}yes{{else}}no{{/if}}", &context), "no");
    assert_eq!(render("{{#unless empty}}yes{{/unless}}", &context), "yes");
}

// Each blocks.
#[test]
fn each_blocks() {
    let context = context();
    assert_eq!(
        render("{{#each gpu}}[{{@index}}] {{this}};{{/each}}", &context),
        "[0] GPU A;[1] GPU B;"
    );
    assert_eq!(
        render("{{#each empty}}x{{else}}none{{/each}}", &context),
        "none"
    );
}

// Keys collects all references.
#[test]
fn keys_collects_all_references() {
    assert_eq!(
        keys("{{os}} {{#if cpu}}{{gpu}}{{/if}} {{#each disks}}{{this}}{{/each}}"),
        vec![
            "os".to_string(),
            "cpu".to_string(),
            "gpu".to_string(),
            "disks".to_string()
        ]
    );
}
