use super::cargo_workspace_crate_map::cargo_workspace_crate_map;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

fn manifests(files: &[(&str, &str)]) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_disk_file(path, text);
    }
    ctx
}

#[test]
fn members_and_globbed_members_map_their_package_names() {
    let ctx = manifests(&[
        ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"crates/*\"]\n"),
        ("app/Cargo.toml", "[package]\nname = \"app\"\n"),
        ("crates/my-core/Cargo.toml", "[package]\nname = \"my-core\"\n"),
        ("crates/target/Cargo.toml", "[package]\nname = \"built\"\n"),
        ("crates/nameless/Cargo.toml", "[package]\nversion = \"1\"\n"),
    ]);
    let memo = RustMemo::default();
    let map = cargo_workspace_crate_map(RustCx { ctx: &ctx, memo: &memo });
    let pairs: Vec<(&str, &str)> = map.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(
        pairs,
        [("app", "app"), ("my-core", "crates/my-core"), ("my_core", "crates/my-core")]
    );
}

#[test]
fn no_root_manifest_is_no_workspace() {
    let ctx = manifests(&[("app/Cargo.toml", "[package]\nname = \"app\"\n")]);
    let memo = RustMemo::default();
    assert!(cargo_workspace_crate_map(RustCx { ctx: &ctx, memo: &memo }).is_empty());
}
