//! A seeded worktree always uses the standard ignore file.

use ::builder::seed::seed_from_sibling;
use ::store::location::{create_directory, database_path, DEFAULT_CODEGRAPH_DIR};
use ::store::Store;

use crate::support::{git, temp_tree, write};

#[test]
fn zit_seed_writes_the_standard_gitignore_over_an_old_or_unignoring_source() {
    let cases: Vec<_> = [
        ("old", "*\n!.gitignore\n"),
        ("no-wildcard", "# mine\nnode_modules\n"),
        ("custom-wildcard", "# mine\n*\n"),
    ].into_iter().map(|(name, source_ignore)| {
        (name, std::thread::spawn(move || {
            let tree = temp_tree(&format!("seed-gitignore-{name}"));
            let source = tree.root.join("source");
            let target = tree.root.join("target");
            std::fs::create_dir(&source).unwrap();
            git(&source, &["init", "-q"]);
            write(&source, "file.rs", "fn fixture() {}\n");
            git(&source, &["add", "."]);
            git(&source, &["commit", "-q", "-m", "fixture"]);
            git(&source, &["worktree", "add", "-q", "--detach", "../target"]);

            let scratch = tree.root.join("standard");
            create_directory(&scratch).unwrap();
            let expected_standard = std::fs::read(scratch.join(DEFAULT_CODEGRAPH_DIR).join(".gitignore")).unwrap();
            let store = Store::open_writer(&database_path(&source)).unwrap();
            store.set_metadata("fixture", "value", 1).unwrap();
            store.close().unwrap();
            std::fs::write(source.join(DEFAULT_CODEGRAPH_DIR).join(".gitignore"), source_ignore).unwrap();

            seed_from_sibling(&target, &source, None, None).unwrap();
            // bridge until 0.2.0 publishes: the old standard unignores its own file.
            if !expected_standard.split(|byte| *byte == b'\n').any(|line| line == b"!.gitignore") {
                let status = git(&target, &["status", "--porcelain", "--untracked-files=all"]);
                assert!(!status.lines().any(|line| line.starts_with(&format!("?? {DEFAULT_CODEGRAPH_DIR}/"))), "{name}: {status}");
            }
            let actual = std::fs::read(target.join(DEFAULT_CODEGRAPH_DIR).join(".gitignore")).unwrap();
            assert_eq!(actual, expected_standard, "{name}: target ignore bytes");
        }))
    }).collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
