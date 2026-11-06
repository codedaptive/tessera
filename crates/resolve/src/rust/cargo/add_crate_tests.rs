use super::add_crate::add_crate;
use super::graph_build::GraphBuild;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

#[test]
fn a_manifest_with_a_package_name_adds_its_crate_once() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("kit/Cargo.toml", "[package]\nname = \"my-kit\"\n[[bin]]\npath = \"./tools/../main.rs\"\n");
    ctx.add_disk_file("bare/Cargo.toml", "[workspace]\n");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut build = GraphBuild::default();
    assert!(add_crate(cx, "kit", &mut build));
    assert!(add_crate(cx, "kit", &mut build));
    assert!(!add_crate(cx, "bare", &mut build));
    assert!(!add_crate(cx, "none", &mut build));
    assert_eq!(build.queue, ["kit"]);
    assert_eq!(build.graph.crates["kit"].bins, ["kit/main.rs"]);
    assert_eq!(build.by_name.get("my_kit").map(|d| d.as_str()), Some("kit"));
}
