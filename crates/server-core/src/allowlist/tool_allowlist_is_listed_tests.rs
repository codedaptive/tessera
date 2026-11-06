use super::ToolAllowlist;

#[test]
fn without_an_allowlist_only_the_default_surface_is_listed() {
    let none = ToolAllowlist::untold(None);
    assert!(none.is_listed("codegraph_explore"));
    assert!(!none.is_listed("codegraph_node"));
    assert!(!none.is_listed("explore_more"));
    assert!(ToolAllowlist::told("").is_listed("codegraph_explore"));
}

#[test]
fn an_allowlist_replaces_the_default_surface() {
    let list = ToolAllowlist::told("node,codegraph_impact,my_tool");
    assert!(!list.is_listed("codegraph_explore"));
    assert!(list.is_listed("codegraph_node"));
    assert!(list.is_listed("codegraph_impact"));
    assert!(list.is_listed("my_tool"));
    assert!(!list.is_listed("codegraph_search"));
}
