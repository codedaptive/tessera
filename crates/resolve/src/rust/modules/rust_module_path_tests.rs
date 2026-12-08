use super::rust_module_path::rust_module_path;
use ::resolve_base::context::MemoryContext;
use crate::rust::{RustCx, RustMemo};

#[test]
fn module_paths_through_files_blocks_and_path_claims() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("Cargo.toml", "[package]\nname = \"my-app\"\n");
    ctx.add_file("src/lib.rs", "pub mod a;\nmod inl { pub mod deep; }\nmod outer { #[path = \"p.rs\"] mod inner; }\n");
    ctx.add_file("src/a.rs", "pub mod b;\n");
    ctx.add_file("src/a/b.rs", "");
    ctx.add_file("src/inl/deep.rs", "");
    ctx.add_file("src/outer/p.rs", "");
    ctx.add_file("src/main.rs", "mod cli;\n");
    ctx.add_file("src/cli.rs", "");
    ctx.add_file("src/orphan.rs", "");
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let rows: &[(&str, Option<(&str, Option<&str>, Option<&str>)>)] = &[
        ("src/lib.rs", Some(("crate", Some("my_app"), None))),
        ("src/a/b.rs", Some(("crate::a::b", Some("my_app"), Some("src/a.rs")))),
        ("src/inl/deep.rs", Some(("crate::inl::deep", Some("my_app"), Some("src/lib.rs")))),
        ("src/outer/p.rs", Some(("crate::outer::inner", Some("my_app"), Some("src/lib.rs")))),
        ("src/cli.rs", Some(("crate::cli", None, Some("src/main.rs")))),
        ("src/a/new.rs", Some(("crate::a::new", Some("my_app"), Some("src/a.rs")))),
        ("src/orphan.rs", None),
    ];
    for &(file, expected) in rows {
        let got = rust_module_path(file, cx);
        let got = got.as_ref().map(|m| (m.module_path.as_str(), m.crate_name.as_deref(), m.parent.as_deref()));
        assert_eq!(got, expected, "{file}");
    }
}
