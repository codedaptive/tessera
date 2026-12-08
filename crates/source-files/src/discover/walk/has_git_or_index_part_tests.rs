use crate::discover::has_git_or_index_part;

#[test]
fn has_git_or_index_part_matches_whole_path_parts() {
    for (path, folder, expected) in [
        (".git/x", ".codegraph", true),
        ("a/.git/b", ".codegraph", true),
        (".codegraph/tessera.db", ".idx", true),
        ("sub/.codegraph-wsl/c.ts", ".idx", true),
        (".idx/c.ts", ".idx", true),
        (".idx/c.ts", ".codegraph", false),
        ("src/a.ts", ".idx", false),
        (".gitignore", ".idx", false),
        ("my.git/x", ".idx", false),
        (".codegraphx/a", ".idx", false),
    ] {
        assert_eq!(has_git_or_index_part(path, folder), expected, "path {path}, folder {folder}");
    }
}
