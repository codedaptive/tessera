//! `MemoryContext` answers the ten `ResolutionContext` reads, in insertion order.

use super::{MemoryContext, ResolutionContext};
use crate::resolve::test_support::node;
use crate::shared::{Language, NodeKind};

fn context() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node(
        "1",
        NodeKind::Function,
        "run",
        "a.ts::run",
        "a.ts",
        Language::Typescript,
        1,
    ));
    ctx.add_node(node(
        "2",
        NodeKind::Function,
        "run",
        "b.ts::run",
        "b.ts",
        Language::Typescript,
        2,
    ));
    ctx.add_node(node(
        "3",
        NodeKind::Class,
        "Box",
        "a.ts::Box",
        "a.ts",
        Language::Typescript,
        5,
    ));
    ctx.add_file("src/a.ts", "export const a = 1;");
    ctx.add_file("src/ui/b.ts", "");
    ctx.add_disk_file("node_modules/pkg/index.js", "module.exports = {};");
    ctx
}

#[test]
fn node_lookups_keep_insertion_order() {
    let ctx = context();
    let ids = |nodes: Vec<crate::shared::Node>| nodes.into_iter().map(|n| n.id).collect::<Vec<_>>();
    assert_eq!(ids(ctx.get_nodes_by_name("run")), ["1", "2"]);
    assert_eq!(ids(ctx.get_nodes_in_file("a.ts")), ["1", "3"]);
    assert_eq!(ids(ctx.get_nodes_by_qualified_name("b.ts::run")), ["2"]);
    assert_eq!(ctx.get_node_by_id("3").unwrap().name, "Box");
}

#[test]
fn a_missing_key_gives_nothing() {
    let ctx = context();
    assert!(ctx.get_nodes_by_name("nope").is_empty());
    assert!(ctx.get_nodes_in_file("nope.ts").is_empty());
    assert!(ctx.get_node_by_id("9").is_none());
}

#[test]
fn indexed_files_are_sorted_and_disk_files_are_not_indexed() {
    let ctx = context();
    assert_eq!(ctx.get_all_files(), ["src/a.ts", "src/ui/b.ts"]);
    assert!(ctx.is_indexed_file("src/a.ts"));
    assert!(!ctx.is_indexed_file("node_modules/pkg/index.js"));
    assert!(ctx.file_exists("node_modules/pkg/index.js"));
    assert_eq!(
        ctx.read_file("src/a.ts").as_deref(),
        Some("export const a = 1;")
    );
    assert_eq!(ctx.read_file("nope"), None);
}

#[test]
fn a_directory_is_not_a_file_and_the_root_is_a_directory() {
    let ctx = context();
    assert!(!ctx.file_exists("src"));
    assert!(ctx.is_directory("") && ctx.is_directory("src") && ctx.is_directory("src/ui"));
    assert!(!ctx.is_directory("src/a.ts") && !ctx.is_directory("sr") && !ctx.is_directory("lib"));
}

#[test]
fn subdirectories_are_listed_sorted_and_once() {
    let mut ctx = context();
    ctx.add_file("src/ui/c.ts", "");
    assert_eq!(ctx.list_directories(""), ["node_modules", "src"]);
    assert_eq!(ctx.list_directories("src"), ["ui"]);
    assert!(ctx.list_directories("src/ui").is_empty());
    assert!(ctx.list_directories("missing").is_empty());
}
