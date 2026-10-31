use super::short_tool_name;

#[test]
fn drops_one_leading_codegraph_prefix() {
    assert_eq!(short_tool_name("codegraph_node"), "node");
    assert_eq!(short_tool_name("node"), "node");
    assert_eq!(short_tool_name("codegraph_codegraph_x"), "codegraph_x");
    assert_eq!(short_tool_name("my_codegraph_x"), "my_codegraph_x");
}
