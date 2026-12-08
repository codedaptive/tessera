use serde_json::Value;

use super::tool_registry::tool_registry;

#[test]
fn zit_grep_blast_orphans_and_suspects_register_in_fork_order_with_project_paths_required() {
    let registry = tool_registry();
    let definitions = registry.definitions();
    let names: Vec<&Value> = definitions.iter().map(|d| &d["name"]).collect();
    assert_eq!(
        names,
        [
            "codegraph_search",
            "codegraph_callers",
            "codegraph_callees",
            "codegraph_impact",
            "codegraph_node",
            "codegraph_explore",
            "codegraph_status",
            "codegraph_files",
            "codegraph_grep",
            "codegraph_blast",
            "codegraph_orphans",
            "codegraph_suspects",
            "codegraph_symbol",
            "codegraph_symbols_in",
            "codegraph_changed",
            "codegraph_parse_check"
        ]
    );
    for definition in &definitions {
        let required = definition["inputSchema"]["required"].as_array().unwrap();
        assert!(
            required.contains(&serde_json::json!("projectPath")),
            "{definition}"
        );
    }
    assert!(registry.get("codegraph_grep").is_some());
    assert!(registry.get("codegraph_blast").is_some());
    assert!(registry.get("codegraph_orphans").is_some());
    assert!(registry.get("codegraph_suspects").is_some());
    assert!(registry.get("codegraph_files").is_some());
    assert!(registry.get("codegraph_explore").is_some());
}
