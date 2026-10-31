use super::MCP_TOOLS_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(MCP_TOOLS_ENV, "CODEGRAPH_MCP_TOOLS");
}
