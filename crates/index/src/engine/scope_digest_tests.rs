use std::path::Path;

use super::scope_digest::scope_digest;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::git::temp_dir;

const CONFIG: &str = "codegraph.json";
const IGNORE: &str = ".gitignore";

/// Removes both scope files from `root`, then writes `files` there.
fn lay(root: &Path, files: &[(&str, &str)]) {
    std::fs::create_dir_all(root).unwrap();
    for name in [CONFIG, IGNORE] {
        let _ = std::fs::remove_file(root.join(name));
    }
    for (name, body) in files {
        std::fs::write(root.join(name), body).unwrap();
    }
}

#[test]
fn scope_digest_changes_exactly_when_a_scope_file_content_changes() {
    // FakeVcs::default() cannot name its rule files, so only codegraph.json and .gitignore vary here.
    let vcs = FakeVcs::default();
    let base: &[(&str, &str)] = &[(CONFIG, "{}"), (IGNORE, "gen.rs\n")];
    // (row, files before, files after, after under another root folder, digests equal)
    #[rustfmt::skip]
    let rows: [(&str, &[(&str, &str)], &[(&str, &str)], bool, bool); 6] = [
        ("the same contents", base, base, false, true),
        ("the same contents under another root: paths are not hashed", base, base, true, true),
        ("codegraph.json edited", base, &[(CONFIG, r#"{"exclude":["gen.rs"]}"#), (IGNORE, "gen.rs\n")], false, false),
        (".gitignore edited", base, &[(CONFIG, "{}"), (IGNORE, "other.rs\n")], false, false),
        ("an empty .gitignore appears where none was", &[(CONFIG, "{}")], &[(CONFIG, "{}"), (IGNORE, "")], false, false),
        ("the same text moved from codegraph.json to .gitignore", &[(CONFIG, "x")], &[(IGNORE, "x")], false, false),
    ];
    for (i, (row, before, after, elsewhere, equal)) in rows.into_iter().enumerate() {
        let dir = temp_dir(&format!("scope-digest-{i}"));
        let first = dir.join("a");
        lay(&first, before);
        let digest_before = scope_digest(&vcs, &first);
        let second = if elsewhere { dir.join("b") } else { first };
        lay(&second, after);
        assert_eq!(scope_digest(&vcs, &second) == digest_before, equal, "{row}");
    }
}
