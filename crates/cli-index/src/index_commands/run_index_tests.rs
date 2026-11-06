use super::{build_index, run_index};
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::shared::PROGRAM_NAME;
use ::store::location::create_directory;
use ::store::location::database_path;
use ::store::Store;

#[test]
fn quiet_still_names_an_uninitialized_explicit_path_and_how_to_initialize_it() {
    let tmp = TempDir::new("cli-run-index");
    let options = IndexOptions { path: Some(tmp.path.to_string_lossy().into_owned()), quiet: true, ..IndexOptions::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run_index(&tmp.path, &options, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
    assert_eq!(status, 1);
    assert!(String::from_utf8(err).unwrap().contains("not initialized in"));
    assert!(String::from_utf8(out).unwrap().contains(&format!("Run \"{PROGRAM_NAME} init\" first")));
    assert!(!tmp.join(".codegraph").exists());
}

/// The `a.py` names the store at `db` holds, read without the process environment's database selection.
fn names_in(db: &std::path::Path) -> Vec<String> {
    let store = Store::open_reader(db).unwrap();
    let names = store.nodes_by_file("a.py").unwrap().into_iter().map(|n| n.name).collect();
    store.close().unwrap();
    names
}

#[test]
fn selected_target_quiet_rebuild_of_an_initialized_root_succeeds() {
    let tmp = TempDir::new("cli-run-index-rebuild");
    // The fake home is a sibling folder: a home inside the project root would be refused as a parent of home.
    let home = TempDir::new("cli-run-index-home");
    create_directory(&tmp.path).unwrap();
    std::fs::write(tmp.join("a.py"), "def alpha():\n    return 1\n").unwrap();
    let env = ServeEnv { home: Some(home.path.clone()), no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    build_index("init", &tmp.path, &database_path(&tmp.path), false, &env, &ASCII_GLYPHS, &mut out, &mut err).unwrap();
    std::fs::write(tmp.join("a.py"), "def replacement():\n    return 1\n").unwrap();
    let options = IndexOptions { path: Some(tmp.path.to_string_lossy().into_owned()), quiet: true, ..IndexOptions::default() };
    // The rebuild must discard the database file it selected, not the project root.
    let status = run_index(&tmp.path, &options, &env, &ASCII_GLYPHS, &mut out, &mut err);
    assert!(matches!(status, Ok(0)), "{status:?}");
    let names = names_in(&database_path(&tmp.path));
    assert!(names.iter().any(|n| n == "replacement"));
    assert!(!names.iter().any(|n| n == "alpha"));
}
