use serde_json::json;
use shared::test_support::TempDir;
use store::location::database_path;
use store::{LayeredStore, MetadataWrites, Store, StoreBatch};
use tool_nav::handlers::callers::handle_callers::handle_callers;
use tool_nav::handlers::impact::handle_impact::handle_impact;
use tool_orphans::handlers::orphans::handle_orphans;
use tool_support::project::IndexedProject;

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;

const IGNORED: &str = "not_indexed_ignored_paths";
const PASSED: &str = "not_indexed_passed_over";
const SOURCE: &str = "pub fn target() {}\n";

fn set_counts(store: &Store, ignored: &str, passed: &str) {
    store.set_metadata(IGNORED, ignored, 0).unwrap();
    store.set_metadata(PASSED, passed, 0).unwrap();
}

fn nav_case(case: &str, expected: &str) {
    let repo = IndexedRepo::new(&format!("walk-counts-{case}"), &[("src/lib.rs", SOURCE)]);
    let db = database_path(repo.root());
    let store = Store::open_writer(&db).unwrap();
    if case == "absent" {
        store.finish_index_job_removing(&StoreBatch::default(), &[], &[IGNORED, PASSED], 0).unwrap();
    } else {
        set_counts(&store, "3", "2");
    }
    store.close().unwrap();
    let project = repo.project();
    let symbol = if case == "missing" { "missing_symbol" } else { "target" };
    let args = json!({"symbol":symbol});
    let result = if case == "impact" {
        handle_impact(&project, args.as_object().unwrap(), None)
    } else {
        handle_callers(&project, args.as_object().unwrap(), None)
    };
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{case}: {answer}");
    assert!(answer.lines().any(|line| line == expected), "{case}: expected {expected:?}, got {answer:?}");
}

macro_rules! nav_rows {
    ($($name:ident: ($case:literal, $expected:literal)),+ $(,)?) => {
        $(#[test] fn $name() { nav_case($case, $expected); })+
    };
}
nav_rows!(
    callers_found: ("found", "May be missing edges: 5 files not in the index"),
    callers_missing: ("missing", "May be missing edges: 5 files not in the index"),
    impact_found: ("impact", "May be missing edges: 5 files not in the index"),
    callers_absent: ("absent", "Complete."),
);

#[test]
fn orphans_counts() {
    let repo = BlastRepo::new("walk-counts-orphans");
    repo.write("src/lib.rs", SOURCE);
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned() {}\n");
    repo.commit("add orphan");
    repo.index();
    let store = Store::open_writer(&database_path(&repo.root)).unwrap();
    set_counts(&store, "3", "2");
    store.close().unwrap();
    let result = handle_orphans(&repo.project(), json!({"base":"base"}).as_object().unwrap(), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{answer}");
    assert!(answer.lines().any(|line| line == "May be missing edges: 5 files not in the index"), "{answer}");
}

fn overlay_case(case: &str, top_counts: Option<(&str, &str)>, expected: &str) {
    let base = IndexedRepo::new(&format!("walk-counts-base-{case}"), &[("src/lib.rs", SOURCE)]);
    let base_db = database_path(base.root());
    let writer = Store::open_writer(&base_db).unwrap();
    set_counts(&writer, "3", "2");
    writer.close().unwrap();
    let top = TempDir::new(&format!("walk-counts-top-{case}"));
    std::fs::create_dir_all(top.path.join("src")).unwrap();
    std::fs::write(top.path.join("src/lib.rs"), SOURCE).unwrap();
    let layer = LayeredStore::create(&database_path(&top.path), Box::new(Store::open_reader(&base_db).unwrap())).unwrap();
    if let Some((ignored, passed)) = top_counts {
        layer.set_metadata(IGNORED, ignored, 0).unwrap();
        layer.set_metadata(PASSED, passed, 0).unwrap();
    }
    drop(layer);
    let project = IndexedProject::open_overlay(&top.path, &[base.root().to_path_buf()]).unwrap();
    let result = handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None);
    let answer = &result.content[0].text;
    assert!(!result.is_error, "{case}: {answer}");
    assert!(answer.contains(expected), "{case}: expected {expected:?}, got {answer:?}");
}

macro_rules! overlay_rows {
    ($($name:ident: ($case:literal, $counts:expr, $expected:literal)),+ $(,)?) => {
        $(#[test] fn $name() { overlay_case($case, $counts, $expected); })+
    };
}
overlay_rows!(
    overlay_inherits_base: ("base", None, "May be missing edges: 5 files not in the index"),
    overlay_wins: ("top", Some(("7", "4")), "May be missing edges: 11 files not in the index"),
);
