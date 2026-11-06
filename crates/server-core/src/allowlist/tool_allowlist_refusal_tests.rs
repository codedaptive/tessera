use super::ToolAllowlist;

#[test]
fn an_untold_session_names_the_process_variable() {
    let u = ToolAllowlist::untold(Some("node"));
    assert_eq!(
        u.refusal("codegraph_explore"),
        "Error: Tool codegraph_explore is disabled via CODEGRAPH_MCP_TOOLS"
    );
}

#[test]
fn a_told_session_names_its_own_list() {
    let t = ToolAllowlist::told("node");
    assert_eq!(
        t.refusal("codegraph_explore"),
        "Error: Tool codegraph_explore is not enabled for this session (CODEGRAPH_MCP_TOOLS)"
    );
}
