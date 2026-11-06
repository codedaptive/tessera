use super::rust_crate_graph_of_tests::workspace;
use super::rust_dependency_crates::rust_dependency_crates;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn dependencies_less_the_projects_own_crates() {
    let ctx = workspace();
    let memo = RustMemo::default();
    let deps = rust_dependency_crates(RustCx { ctx: &ctx, memo: &memo });
    let names: Vec<&str> = deps.iter().map(|c| c.as_str()).collect();
    assert_eq!(names, ["shared"]);
}
