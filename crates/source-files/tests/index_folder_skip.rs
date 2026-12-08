use std::fs;
use std::path::Path;

use shared::test_repo::{git, TempDir};
use source_files::{scan_directory, scan_directory_with_options, ScanConfig, ScanSkipStats};

fn write(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn walk_skips_the_configured_index_folder_and_codegraph_folders() {
    let tree = TempDir::new("index-folder-skip-walk");
    for path in [".idx/a.ts", ".codegraph/b.ts", ".codegraph-wsl/c.ts", "keep.ts"] {
        write(&tree.path, path, "x");
    }
    let cases: &[(&str, &[&str])] = &[
        (".idx", &["keep.ts"]),
        (".codegraph", &[".idx/a.ts", "keep.ts"]),
    ];
    for (folder, expected) in cases {
        let config = ScanConfig { index_folder: (*folder).into(), ..ScanConfig::default() };
        let mut files = scan_directory(&tree.path, &config);
        files.sort();
        assert_eq!(files, *expected, "index folder {folder}");
    }
}

#[test]
fn git_ignored_tally_skips_the_configured_index_folder() {
    let tree = TempDir::new("index-folder-skip-git");
    let root = &tree.path;
    git(root, &["init", "-q"]);
    write(root, ".gitignore", "build/\n");
    write(root, ".idx/.gitignore", "*\n");
    write(root, ".idx/index.db", "x");
    write(root, "build/out.ts", "x");
    write(root, "keep.ts", "x");
    // `build/` counts 1. Under another folder name, `.idx/` is an ordinary folder whose own `*` ignores its two
    // entries but not itself, so each entry counts: 1 + 2.
    for (folder, expected) in [(".idx", 1), (".codegraph", 3)] {
        let config = ScanConfig { index_folder: folder.into(), ..ScanConfig::default() };
        let mut stats = ScanSkipStats::default();
        let files = scan_directory_with_options(root, &config, None, Some(&mut stats));
        assert!(files.iter().any(|path| path == "keep.ts"), "index folder {folder}: {files:?}");
        assert_eq!(stats.ignored_paths, expected, "index folder {folder}");
    }
}
