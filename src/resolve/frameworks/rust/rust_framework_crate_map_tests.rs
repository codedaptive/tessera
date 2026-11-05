use super::rust_framework_crate_map::rust_framework_crate_map;
use crate::resolve::{context::MemoryContext, rust::{RustCx, RustMemo}};
use std::sync::Arc;

#[test]
fn aliases_overwrite_in_place_and_the_framework_cache_is_separate() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[workspace]\nmembers = ['a', 'b', 'c']");
    for (dir, name) in [("a", "my-core"), ("b", "other"), ("c", "my-core")] {
        ctx.add_disk_file(&format!("{dir}/Cargo.toml"), &format!("[package]\nname = '{name}'"));
    }
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let map = rust_framework_crate_map(cx);
    assert_eq!(&*map, &[("my-core".into(), "c".into()), ("my_core".into(), "c".into()), ("other".into(), "b".into())]);
    assert!(Arc::ptr_eq(&map, &rust_framework_crate_map(cx)));
    assert!(memo.crate_map.get("").is_none());
}
