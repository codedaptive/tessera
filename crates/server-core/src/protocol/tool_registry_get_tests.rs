use super::fake_tool::{echo, FailingTool};
use super::ToolRegistry;

#[test]
fn finds_a_tool_by_its_exact_name() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("codegraph_echo"));
    registry.register(Box::new(FailingTool));
    assert_eq!(
        registry.get("codegraph_echo").map(|t| t.name()),
        Some("codegraph_echo")
    );
    assert_eq!(
        registry.get("codegraph_fail").map(|t| t.name()),
        Some("codegraph_fail")
    );
    assert!(registry.get("echo").is_none());
    assert!(registry.get("").is_none());
}
