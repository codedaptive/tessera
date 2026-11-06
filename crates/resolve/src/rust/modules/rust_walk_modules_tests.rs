use super::rust_file_module::rust_file_module;
use super::rust_walk_modules::rust_walk_modules;
use super::walked::Walked;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;

fn segs(path: &str) -> Vec<String> {
    path.split("::").map(String::from).collect()
}

#[test]
fn crate_super_and_self_paths_walk_the_projects_modules() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    let file = |p: &str| match rust_walk_modules(&segs(p), &caller, cx, 0) {
        Some(Walked::Module(m)) => Some(m.file),
        _ => None,
    };
    assert_eq!(file("crate::util").as_deref(), Some("src/util.rs"));
    assert_eq!(file("super::models").as_deref(), Some("src/models.rs"));
    assert_eq!(file("app::util").as_deref(), Some("src/util.rs"));
    assert_eq!(file("self").as_deref(), Some("src/caller.rs"));
    assert_eq!(file("crate::nothing"), None);
}

#[test]
fn std_and_dependency_paths_are_outside() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let caller = rust_file_module("src/caller.rs", cx);
    assert_eq!(rust_walk_modules(&segs("std::fs"), &caller, cx, 0), Some(Walked::Outside));
    assert_eq!(rust_walk_modules(&segs("external::x"), &caller, cx, 0), Some(Walked::Outside));
    assert_eq!(rust_walk_modules(&segs("unknown"), &caller, cx, 0), None);
}
