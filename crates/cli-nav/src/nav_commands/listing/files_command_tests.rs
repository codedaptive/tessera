//! The fork's `files` body (`codegraph.ts:1851-1945`): nothing indexed and nothing matching are info answers; a
//! set `--filter` is a path prefix and a set `--pattern` the fork's unanchored glob; `--json` wins over the
//! format; an unknown format is the tree; a set `--max-depth` is `parseInt`'s; every text answer ends blank.

use super::files_command;
use crate::nav_commands::support::NavArgs;
use ::cli_support::UNICODE_GLYPHS as G;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::PROGRAM_NAME;
use ::tool_support::project::test_project::file_record;
use ::tool_support::project::test_project::TestProject;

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
    let status = files_command(&project, &args, &G, &mut out).unwrap();
    project.close().unwrap();
    (status, String::from_utf8(out).unwrap())
}

fn flat(paths: &[&str]) -> String {
    let lines: String = paths.iter().map(|p| format!("  {p}\n")).collect();
    format!("\nFiles ({}):\n\n{lines}\n", paths.len())
}

#[test]
fn an_empty_index_says_to_index_first() {
    assert_eq!(run(&[], &[]), (0, format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n", G.info)));
    assert_eq!(run(&[], &[("--json", "true")]).1, format!("{} No files indexed. Run \"{PROGRAM_NAME} index\" first.\n", G.info));
}

#[test]
fn the_filter_is_a_plain_path_prefix_and_an_empty_one_is_unset() {
    let flat_bare = [("--format", "flat"), ("--no-metadata", "true")];
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src")]).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "src/de")]).1, flat(&["src/deep/b.ts"]));
    assert_eq!(run(&records(), &[flat_bare[0], flat_bare[1], ("--filter", "")]).1, flat(&["lib/c.py", "src/a.ts", "src/deep/b.ts"]));
}

#[test]
fn the_pattern_is_an_unanchored_glob() {
    let opts = |pattern| [("--format", "flat"), ("--no-metadata", "true"), ("--pattern", pattern)];
    assert_eq!(run(&records(), &opts("*.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("src/*.ts")).1, flat(&["src/a.ts"]));
    assert_eq!(run(&records(), &opts("src/**.ts")).1, flat(&["src/a.ts", "src/deep/b.ts"]));
    assert_eq!(run(&records(), &opts("c.p?")).1, flat(&["lib/c.py"]));
}

#[test]
fn nothing_left_after_the_filters_is_an_info_answer() {
    assert_eq!(
        run(&records(), &[("--filter", "nope")]),
        (0, format!("{} No files found matching the criteria.\n", G.info))
    );
}

#[test]
fn json_is_every_matching_record_in_the_stores_order_whatever_the_format() {
    let (status, out) = run(&records(), &[("--json", "true"), ("--format", "flat"), ("--filter", "src")]);
    assert_eq!(status, 0);
    let list: serde_json::Value = serde_json::from_str(&out).unwrap();
    let paths: Vec<&str> = list.as_array().unwrap().iter().map(|f| f["path"].as_str().unwrap()).collect();
    assert_eq!(paths, ["src/a.ts", "src/deep/b.ts"]);
}

#[test]
fn the_tree_is_the_default_and_the_answer_for_an_unknown_format() {
    let (b, l, p) = (G.tree_branch, G.tree_last, G.tree_pipe);
    let tree = format!(
        "\nProject Structure (3 files):\n\n{b}lib\n{p}{l}c.py\n{l}src\n    {b}deep\n    {p}{l}b.ts\n    {l}a.ts\n\n"
    );
    for options in [vec![("--no-metadata", "true")], vec![("--no-metadata", "true"), ("--format", "xml")]] {
        assert_eq!(run(&records(), &options), (0, tree.clone()), "{options:?}");
    }
}

#[test]
fn max_depth_is_parse_int_and_an_empty_or_nan_one_limits_nothing() {
    let (b, l) = (G.tree_branch, G.tree_last);
    let bare = ("--no-metadata", "true");
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "1.9")]).1, format!("\nProject Structure (3 files):\n\n{b}lib\n{l}src\n\n"));
    assert_eq!(run(&records(), &[bare, ("--max-depth", "0")]).1, "\nProject Structure (3 files):\n\n\n");
    let all = run(&records(), &[bare]).1;
    for depth in ["", "abc"] {
        assert_eq!(run(&records(), &[bare, ("--max-depth", depth)]).1, all, "{depth:?}");
    }
}

#[test]
fn grouped_and_flat_end_with_a_blank_line() {
    let grouped = run(&records(), &[("--format", "grouped")]).1;
    assert_eq!(
        grouped,
        "\nFiles by Language (3 total):\n\ntypescript (2):\n  src/a.ts (2 symbols)\n  src/deep/b.ts (1 symbols)\n\n\
         python (1):\n  lib/c.py (3 symbols)\n\n\n"
    );
    assert!(run(&records(), &[("--format", "flat")]).1.ends_with("(typescript, 1 symbols)\n\n"));
}
