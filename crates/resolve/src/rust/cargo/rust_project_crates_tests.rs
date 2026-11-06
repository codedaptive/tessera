use super::rust_crate_graph_of_tests::workspace;
use super::rust_project_crates::rust_project_crates;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn the_workspace_members_are_the_projects_crates() {
    let ctx = workspace();
    let memo = RustMemo::default();
    let crates = rust_project_crates(RustCx { ctx: &ctx, memo: &memo });
    let names: Vec<&str> = crates.iter().map(|c| c.as_str()).collect();
    assert_eq!(names, ["app", "examples", "facade", "helper"]);
}
