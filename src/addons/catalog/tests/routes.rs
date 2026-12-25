use super::super::layer::apply_route;
use super::super::source::parse;

// Routed layer catalogs inherit repo and category from the route.
#[test]
fn routes_fill_layer_repo_and_category() {
    let central = parse(
        r#"{
            "schema_version": 1,
            "catalog_version": "0.1.0",
            "default_category": "dev",
            "routes": [
                {
                    "category": "dev",
                    "priority": 0,
                    "repo": "https://github.com/xfetch-layers/dev.git",
                    "index": "https://raw.githubusercontent.com/xfetch-layers/dev/main/index.json"
                }
            ],
            "entries": []
        }"#,
    )
    .expect("central catalog");
    assert_eq!(central.default_category.as_deref(), Some("dev"));
    assert_eq!(central.routes[0].category, "dev");

    let route_index = parse(
        r#"{
            "schema_version": 1,
            "entries": [
                {
                    "name": "git-context",
                    "description": "Git context",
                    "version": "0.1.0",
                    "kind": "layer",
                    "runtime": "native",
                    "path": "layers/git-context",
                    "install": "git-context"
                }
            ]
        }"#,
    )
    .expect("route index");
    let mut entry = route_index.entries.into_iter().next().expect("entry");
    apply_route(&central.routes[0], &mut entry);
    assert_eq!(
        entry.repo.as_deref(),
        Some("https://github.com/xfetch-layers/dev.git")
    );
    assert_eq!(entry.category.as_deref(), Some("dev"));
    assert!(entry.matches("dev"));
}
