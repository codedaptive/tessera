use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_file_module::rust_file_module;
use super::rust_module_within::rust_module_within;
use super::rust_submodule::rust_submodule;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;

#[test]
fn a_module_is_within_itself_its_parents_block_and_its_crate_root() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let util = rust_file_module("src/util.rs", cx);
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    let models = rust_file_module("src/models.rs", cx);
    assert!(rust_module_within(&inner, &util, cx));
    assert!(!rust_module_within(&util, &inner, cx));
    assert!(rust_module_within(&util, &root, cx));
    assert!(!rust_module_within(&models, &util, cx));
}
