use super::is_always_ignored::is_always_ignored;

#[test]
fn git_and_data_folders_at_any_depth() {
    for rel in [".git", ".git/index", "sub/.git/HEAD", ".codegraph/tessera.db", "a/.codegraph-wsl/x", ".codegraph-win"] {
        assert!(is_always_ignored(rel), "{rel}");
    }
    for rel in ["src/a.rs", ".gitignore", ".github/workflows/ci.yml", "codegraph/x.rs", ".codegraphx/a"] {
        assert!(!is_always_ignored(rel), "{rel}");
    }
}
