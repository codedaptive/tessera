use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_file_module::rust_file_module;
use super::rust_submodule::rust_submodule;
use super::rust_super_module::rust_super_module;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;

#[test]
fn super_of_a_file_module_an_inline_module_and_a_root() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let util = rust_file_module("src/util.rs", cx);
    assert_eq!(rust_super_module(&util, cx).map(|m| m.file).as_deref(), Some("src/lib.rs"));
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    let up = rust_super_module(&inner, cx).expect("util");
    assert_eq!((up.file.as_str(), up.block), ("src/util.rs", None));
    let root = rust_crate_root_module("src/util.rs", cx).expect("root");
    assert_eq!(rust_super_module(&root, cx), None);
}
