use super::rust_crate_graph_of::rust_crate_graph_of;
use ::resolve_base::context::MemoryContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;

/// The fork's rust-private-item-scope workspace: `helper` through the workspace's table as a dotted key, a facade that
/// renames a path dependency outside the members, and an examples crate nothing depends on.
pub(super) fn workspace() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (path, text) in [
        ("Cargo.toml", "[workspace]\nmembers = [\"app\", \"examples\", \"facade\", \"helper\"]\n\n[workspace.dependencies]\nhelper = { path = \"helper\" }\n"),
        ("app/Cargo.toml", "[package]\nname = \"app\"\n\n[dependencies]\nfacade = { path = \"../facade\" }\n\n[dev-dependencies]\nhelper.workspace = true\n"),
        ("examples/Cargo.toml", "[package]\nname = \"examples\"\n\n[dependencies]\napp = { path = \"../app\" }\n"),
        ("facade/Cargo.toml", "[package]\nname = \"facade\"\n\n[dependencies]\nshared = { package = \"shared-types\", path = \"../types\" }\n"),
        ("helper/Cargo.toml", "[package]\nname = \"helper\"\n"),
        ("types/Cargo.toml", "[package]\nname = \"shared-types\"\n"),
    ] {
        ctx.add_disk_file(path, text);
    }
    ctx
}

#[test]
fn members_and_their_path_dependencies_are_crates_with_their_reach() {
    let ctx = workspace();
    let memo = RustMemo::default();
    let g = rust_crate_graph_of(RustCx { ctx: &ctx, memo: &memo });
    let dirs: Vec<&str> = g.crates.keys().map(|d| d.as_str()).collect();
    assert_eq!(dirs, ["app", "examples", "facade", "helper", "types"]);
    assert_eq!(g.crates["types"].name, "shared_types");
    let app = &g.crates["app"];
    assert_eq!(app.keys.get("helper").map(|d| d.as_str()), Some("helper"));
    assert!(!app.deps.contains("helper"), "a dev-dependency is no re-export source");
    let reach: Vec<&str> = g.reach["examples"].iter().map(|d| d.as_str()).collect();
    assert_eq!(reach, ["app", "examples", "facade", "types"]);
}

#[test]
fn a_root_package_is_the_crate_at_the_root() {
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("Cargo.toml", "[package]\nname = \"my-app\"\n[lib]\npath = \"src/core.rs\"\n");
    let memo = RustMemo::default();
    let g = rust_crate_graph_of(RustCx { ctx: &ctx, memo: &memo });
    assert_eq!(g.crates[""].name, "my_app");
    assert_eq!(g.crates[""].lib.as_deref(), Some("src/core.rs"));
}
