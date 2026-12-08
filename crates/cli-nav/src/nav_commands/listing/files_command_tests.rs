//! The fork's `files` body (`codegraph.ts:1975-2090` at `4fdda779`): nothing indexed and nothing matching are info answers; a
//! set `--filter` is a path prefix and a set `--pattern` the fork's unanchored glob; `--json` wins over the
//! format; an unknown format is the tree; a set `--max-depth` is `parseInt`'s; every text answer ends with one blank
//! line, a `Stale:` line per listed file that differs on disk, and the `Index:` lines (SPEC-codegraph-server rule 53).

use super::files_command;
use crate::nav_commands::support::NavArgs;
use ::cli_support::{Glyphs, ANSI_COLORS, UNICODE_GLYPHS as G};

fn color_files(format: &str) -> String {
    let p = TestProject::with_rows("nav-files-color", &[], &[], &[file_record("a.ts", Language::Typescript, 2)], false);
    let project = p.open();
    let args = NavArgs { options: [("--format".into(), format.into())].into_iter().collect(), positionals: Vec::new() };
    let g = Glyphs { colors: ANSI_COLORS, ..G };
    let mut out = Vec::new();
    files_command(&project, &args, &g, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn rit_color_files_flat_header_and_metadata() {
    assert_eq!(color_files("flat"), "\x1b[1m\nFiles (1):\n\x1b[0m\n  a.ts \x1b[2m(typescript, 2 symbols)\x1b[0m\n\nIndex: no revision write 0\n");
}

#[test]
fn rit_color_files_grouped_header_language_and_metadata() {
    assert_eq!(color_files("grouped"), "\x1b[1m\nFiles by Language (1 total):\n\x1b[0m\n\x1b[36mtypescript (1):\x1b[0m\n  a.ts \x1b[2m(2 symbols)\x1b[0m\n\nIndex: no revision write 0\n");
}

#[test]
fn rit_color_files_tree_heading_and_metadata() {
    assert_eq!(color_files("tree"), format!("\x1b[1m\nProject Structure (1 files):\n\x1b[0m\n{}a.ts\x1b[2m (typescript, 2 symbols)\x1b[0m\n\nIndex: no revision write 0\n", G.tree_last));
}

#[test]
fn rit_color_files_empty_index_info() {
    let p = TestProject::with_rows("nav-files-empty-color", &[], &[], &[], false);
    let project = p.open();
    let args = NavArgs { options: Default::default(), positionals: Vec::new() };
    let g = Glyphs { colors: ANSI_COLORS, ..G };
    let mut out = Vec::new();
    files_command(&project, &args, &g, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[34m{}\x1b[0m No files indexed. Run \"{PROGRAM_NAME} index\" first.\n\n{INDEX}", g.info));
}
use ::shared::{FileRecord, Language, PROGRAM_NAME};
use ::tool_support::project::test_project::{file_record, TestProject};

/// The end of every text answer on a `TestProject`, whose index records no revision and no finished write.
const INDEX: &str = "Index: no revision write 0\n";

fn records() -> Vec<FileRecord> {
    vec![
        file_record("src/a.ts", Language::Typescript, 2),
        file_record("src/deep/b.ts", Language::Typescript, 1),
        file_record("lib/c.py", Language::Python, 3),
    ]
}

fn run(files: &[FileRecord], options: &[(&str, &str)]) -> (i32, String) {
    let p = TestProject::with_rows("nav-files", &[], &[], files, false);
    let project = p.open();
    let args = NavArgs {
        options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(),
        positionals: Vec::new(),
    };
    let mut out = Vec::new();
    let status = files_command(&project, &args, &G, &mut out, &mut Vec::new()).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

fn flat(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n{INDEX}", paths.len())
}

#[test]
fn rit_an_empty_index_says_to_index_first() {
    assert_eq!(run(&[], &[]), (0, format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n\n{INDEX}", G.info)));
    assert_eq!(run(&[], &[("--json", "true")]).1, format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n", G.info));
}

#[test]
fn rit_the_filter_is_a_plain_path_prefix_and_an_empty_one_is_unset() {
    let flat_bare = [("--format", "flat"), ("--no-metadata", "true")];
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src")]).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src/de")]).1, flat(&["src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "")]).1, flat(&["lib/c.py", "src/a.ts", "src/deep/b.ts"]));
}

#[test]
fn rit_the_pattern_is_an_unanchored_glob() {
    let opts = |pattern| [("--format", "flat"), ("--no-metadata", "true"), ("--pattern", pattern)];
    assert_eq!(run(&records(), &opts("*.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("src/*.ts")).1, flat(&["src/a.ts"]));
    assert_eq!(run(&records(), &opts("src/**.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("c.p?")).1, flat(&["lib/c.py"]));
}

#[test]
fn rit_nothing_left_after_the_filters_is_an_info_answer() {
    assert_eq!(
        run(&records(), &[("--filter", "nope")]),
        (0, format!("{} No files found matching the criteria.\n\n{INDEX}", G.info))
    );
}

#[test]
fn rit_json_is_every_matching_record_in_the_stores_order_whatever_the_format() {
    let (status, out) = run(&records(), &[("--json", "true"), ("--format", "flat"), ("--filter", "src")]);
    assert_eq!(status, 0);
    let list: serde_json::Value = serde_json::from_str(&out).unwrap();
    let paths: Vec<&str> = list.as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["src/a.ts", "src/deep/b.ts"]);
}

#[test]
fn rit_max_depth_is_parse_int_and_an_empty_or_nan_one_limits_nothing() {
    let (b, l) = (G.tree_branch, G.tree_last);
    let bare = ("--no-metadata", "true");
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n{INDEX}"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1.9")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n{INDEX}"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "0")]).1, format!("\nProject Structure (3 files):\n\n{INDEX}"));
    let all = run(&records(), &[bare]).1;
    for depth in ["", "abc"] {
        assert_eq!(run(&records(), &[bare, ("--max-depth", depth)]).1, all, "{depth:?}");
    }
}

#[test]
fn rit_grouped_and_flat_end_with_one_blank_line_then_the_index_line() {
    let grouped = run(&records(), &[("--format", "grouped")]).1;
    assert_eq!(
        grouped,
        "\nFiles by Language (3 total):\n\ntypescript (2):\n  src/a.ts (2 symbols)\n  src/deep/b.ts (1 symbols)\n\n\
         python (1):\n  lib/c.py (3 symbols)\n\nIndex: no revision write 0\n"
    );
    assert!(run(&records(), &[("--format", "flat")]).1.ends_with("(typescript, 1 symbols)\n\nIndex: no revision write 0\n"));
}

#[test]
fn zit_a_listed_file_that_differs_on_disk_is_named_stale_before_the_index_line() {
    let p = TestProject::with_rows("nav-files-stale", &[], &[], &records(), false);
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a.ts"), "export const edited = 1;\n").unwrap();
    let project = p.open();
    let answer = |options: &[(&str, &str)]| {
        let args = NavArgs { options: options.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), positionals: Vec::new() };
        let mut out = Vec::new();
        files_command(&project, &args, &G, &mut out, &mut Vec::new()).unwrap();
        String::from_utf8(out).unwrap()
    };
    assert_eq!(
        answer(&[("--format", "flat"), ("--no-metadata", "true")]),
        "\nFiles (3):\n\n  lib/c.py\n  src/a.ts\n  src/deep/b.ts\n\nStale: src/a.ts\nIndex: no revision write 0\n"
    );
    let json = answer(&[("--json", "true")]);
    assert!(json.trim_end().ends_with(']'), "the JSON list has no end lines: {json}");
    project.close().unwrap();
}
