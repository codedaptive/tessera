use super::expand_rust_members::expand_rust_members;
use crate::resolve::context::MemoryContext;

#[test]
fn literal_members_clean_slashes_and_deduplicate_without_globbing() {
    let ctx = MemoryContext::default();
    let members = ["crates\\alpha/", "crates/alpha", "missing"].map(String::from);
    assert_eq!(
        expand_rust_members(&members, &ctx),
        ["crates/alpha", "missing"]
    );
}

#[test]
fn root_glob_walks_depth_first_but_never_hidden_or_skipped_children() {
    let mut ctx = MemoryContext::default();
    for path in [
        "a/sub/Cargo.toml",
        "b/Cargo.toml",
        "a/target/no/Cargo.toml",
        ".hidden/Cargo.toml",
    ] {
        ctx.add_disk_file(path, "");
    }
    assert_eq!(
        expand_rust_members(&["**".into()], &ctx),
        ["a", "a/sub", "b"]
    );
}

#[test]
fn cargo_glob_member_expansion_keeps_regex_forms_and_skips_oversized_fork_crashes() {
    let mut ctx = MemoryContext::default();
    for path in ["crates/10/Cargo.toml", "crates/alpha/Cargo.toml"] {
        ctx.add_disk_file(path, "");
    }
    // Oracle: crates/{10..12}* emits crates/[10-12]... and matches crates/10, not crates/alpha.
    assert_eq!(
        expand_rust_members(&["crates/{10..12}*".into()], &ctx),
        ["crates/10"]
    );
    assert!(expand_rust_members(&[format!("{}*", "a".repeat(65536))], &ctx).is_empty());
}
