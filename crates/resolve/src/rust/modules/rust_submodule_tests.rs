use super::rust_crate_root_module::rust_crate_root_module;
use super::rust_submodule::rust_submodule;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::sample_rust_project;

#[test]
fn a_module_in_a_file_and_one_declared_inline() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let root = rust_crate_root_module("src/lib.rs", cx).expect("root");
    let util = rust_submodule(&root, "util", cx, 0).expect("util");
    assert_eq!((util.file.as_str(), util.dir.as_str(), util.block), ("src/util.rs", "src/util", None));
    let inner = rust_submodule(&util, "inner", cx, 0).expect("inner");
    assert_eq!((inner.file.as_str(), inner.dir.as_str(), inner.block), ("src/util.rs", "src/util/inner", Some(0)));
    assert_eq!(rust_submodule(&root, "nothing", cx, 0), None);
}
