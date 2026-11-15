use super::{
    grep_error::GrepError, grep_options::GrepOptions, search_index_text::search_index_text,
};
use crate::project::test_project::TestProject;
use ::shared::Language;
use std::os::unix::fs::symlink;

fn rg() -> String {
    let program =
        super::rg_program::rg_program(None, std::env::var("CODEGRAPH_RG").ok().as_deref());
    assert!(
        std::process::Command::new(&program)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success()),
        "ripgrep is required for this test: install rg or set CODEGRAPH_RG"
    );
    program
}

#[test]
fn rit_scope_is_segment_aware_and_scope_check_precedes_focus() {
    let p = TestProject::new(
        "grep-scope",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/ab", Language::Typescript, 0),
        ],
        false,
    );
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        focus: Some(vec!["elsewhere".into()]),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "hit", &opts).unwrap();
    assert_eq!(result.files_searched, 0);
    assert!(result.hits.is_empty());
    let opts = GrepOptions {
        in_prefix: Some("src/abc".into()),
        ..Default::default()
    };
    match search_index_text(&p.open(), "hit", &opts) {
        Err(GrepError::Scope(message)) => assert_eq!(
            message,
            "nothing indexed under \"src/abc/\" (or any path prefix)"
        ),
        _ => panic!("expected Scope"),
    }
}

#[test]
fn rit_invalid_pattern_is_v8_error_before_rg_and_fixed_is_literal() {
    let rg = rg();
    let p = TestProject::new("grep-pattern", &[("a", Language::Typescript, 0)], false);
    std::fs::write(p.root().join("a"), "(\n").unwrap();
    let opts = GrepOptions {
        ignore_case: true,
        rg_path: Some(rg.clone()),
        ..Default::default()
    };
    match search_index_text(&p.open(), "(", &opts) {
        Err(GrepError::Pattern(message)) => assert_eq!(
            message,
            "Invalid regular expression: /(/i: Unterminated group"
        ),
        _ => panic!("expected Pattern"),
    }
    let result = search_index_text(
        &p.open(),
        "(",
        &GrepOptions {
            fixed: true,
            rg_path: Some(rg),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.hits.len(), 1);
}

#[test]
fn rit_focus_cap_case_and_utf16_column_apply_to_real_search() {
    let rg = rg();
    let p = TestProject::new(
        "grep-hits",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/b", Language::Typescript, 0),
            ("other", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src")).unwrap();
    std::fs::write(p.root().join("src/a"), "é😀Needle\nneedle\n").unwrap();
    std::fs::write(p.root().join("src/b"), "NEEDLE\n").unwrap();
    std::fs::write(p.root().join("other"), "needle\n").unwrap();
    let opts = GrepOptions {
        focus: Some(vec!["src".into()]),
        ignore_case: true,
        max_hits: 1,
        batch_bytes: 1,
        rg_path: Some(rg.clone()),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
    assert_eq!(result.hits[0].column, Some(3));
    assert_eq!(result.truncated.hits, 2);
    assert_eq!(result.truncated.files, 0);
    let empty = search_index_text(
        &p.open(),
        "needle",
        &GrepOptions {
            focus: Some(vec![]),
            rg_path: Some(rg),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(empty.files_searched, 0);
    assert!(empty.hits.is_empty());
}

#[test]
fn rit_scoped_directory_excludes_a_matching_sibling_with_the_same_prefix() {
    let rg = rg();
    let p = TestProject::new(
        "grep-scope-segments",
        &[
            ("src/a/x", Language::Typescript, 0),
            ("src/ab/y", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/a")).unwrap();
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a/x"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        rg_path: Some(rg),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a/x");
}

#[test]
fn rit_scoped_prefix_also_matches_an_indexed_file_at_the_exact_path() {
    let rg = rg();
    let p = TestProject::new(
        "grep-scope-exact",
        &[
            ("src/a", Language::Typescript, 0),
            ("src/ab/y", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::create_dir_all(p.root().join("src/ab")).unwrap();
    std::fs::write(p.root().join("src/a"), "needle\n").unwrap();
    std::fs::write(p.root().join("src/ab/y"), "needle\n").unwrap();
    let opts = GrepOptions {
        in_prefix: Some("src/a".into()),
        rg_path: Some(rg),
        ..Default::default()
    };
    let result = search_index_text(&p.open(), "needle", &opts).unwrap();
    assert_eq!(result.files_searched, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "src/a");
}

#[test]
fn rit_unreadable_indexed_file_counts_as_truncated() {
    use std::os::unix::fs::PermissionsExt;

    let rg = rg();
    let uid = std::process::Command::new("id").arg("-u").output().unwrap();
    assert!(uid.status.success());
    if String::from_utf8(uid.stdout).unwrap().trim() == "0" {
        eprintln!("skipping: root can read chmod 000 files");
        return;
    }
    let p = TestProject::new(
        "grep-unreadable",
        &[
            ("ok", Language::Typescript, 0),
            ("unreadable", Language::Typescript, 0),
        ],
        false,
    );
    std::fs::write(p.root().join("ok"), "needle\n").unwrap();
    let blocked = p.root().join("unreadable");
    std::fs::write(&blocked, "needle\n").unwrap();
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let result = search_index_text(
        &p.open(),
        "needle",
        &GrepOptions {
            rg_path: Some(rg),
            ..Default::default()
        },
    );
    std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o600)).unwrap();
    let result = result.unwrap();
    assert_eq!(result.files_searched, 2);
    assert_eq!(result.truncated.files, 1);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}

#[test]
fn rit_missing_and_external_symlinks_count_as_truncated_files() {
    let rg = rg();
    let p = TestProject::new(
        "grep-skipped",
        &[
            ("ok", Language::Typescript, 0),
            ("missing", Language::Typescript, 0),
            ("escape", Language::Typescript, 0),
        ],
        false,
    );
    let outside = ::shared::test_support::TempDir::new("grep-outside-index");
    std::fs::write(p.root().join("ok"), "needle\n").unwrap();
    std::fs::write(outside.join("secret"), "needle\n").unwrap();
    symlink(outside.join("secret"), p.root().join("escape")).unwrap();
    let result = search_index_text(
        &p.open(),
        "needle",
        &GrepOptions {
            rg_path: Some(rg),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.files_searched, 3);
    assert_eq!(result.truncated.files, 2);
    assert_eq!(result.hits.len(), 1);
    assert_eq!(result.hits[0].path, "ok");
}
