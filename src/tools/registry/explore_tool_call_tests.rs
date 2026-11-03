use crate::server::protocol::Tool;
use crate::tools::handlers::explore::{explore_definition, handle_explore};
use super::{explore_tool::ExploreTool, project_tool::ProjectTool};
#[test]
fn the_adapter_keeps_the_registered_name_and_definition() {
    let tool = ExploreTool { project: ProjectTool { name: "codegraph_explore", definition: explore_definition, answer: handle_explore, worktree_notice: true } };
    assert_eq!(tool.name(), "codegraph_explore");
    assert_eq!(tool.definition(), explore_definition());
}
