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
            "codegraph_parse_check",
            "codegraph_references",
            "codegraph_reachable",
            "codegraph_orphaned_by",
            "codegraph_module_path",
            "codegraph_imports",
            "codegraph_inline_check"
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
    assert!(registry.get("codegraph_references").is_some());
    assert!(registry.get("codegraph_reachable").is_some());
    assert!(registry.get("codegraph_orphaned_by").is_some());
    assert!(registry.get("codegraph_module_path").is_some());
    assert!(registry.get("codegraph_imports").is_some());
    assert!(registry.get("codegraph_inline_check").is_some());
}

mod integration {
    use super::super::tool_registry::tool_registry;

    #[test]
    fn zit_prompt_hook_is_a_cli_command_that_picks_its_own_index() {
        let registry = tool_registry();
        let command = registry.cli_command("prompt-hook").expect("prompt-hook is registered");
        assert!(command.picks_its_own_index());
    }
}
