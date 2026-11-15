//! Who shares explore history: a second session on the same engine starts clean, aliases and subfolders of one project
//! share its history under its resolved root, and two projects under one anchor keep separate histories.
use serde_json::json;
use ::shared::test_support::TempDir;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_env::opted_in;
use super::tool_explore_session_fixture::{ask, engine, explore, index_at, session, snapshot, ALPHA, BETA, BOTH};
use super::tool_explore_session_read::{call_count, pointed_at, project_of};

#[test]
fn rit_a_second_session_on_the_same_engine_starts_clean_and_leaves_the_first_alone() {
    if opted_in("tool_explore_session_isolation::rit_a_second_session_on_the_same_engine_starts_clean_and_leaves_the_first_alone") {
        return;
    }
    let repo = IndexedRepo::new("explore-session-second", &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)]);
    let root = repo.root();
    let engine = engine();
    let first = session(&engine, root);
    explore(&first, root, BOTH);
    assert_eq!(pointed_at(&explore(&first, root, BOTH).text).len(), 1);
    let second = session(&engine, root);
    let fresh = explore(&second, root, BOTH);
    assert!(pointed_at(&fresh.text).is_empty(), "{}", fresh.text);
    assert!(fresh.text.contains("alpha-body") && fresh.text.contains("beta-body"), "{}", fresh.text);
    assert_eq!(call_count(&snapshot(&second, root), root), 1);
    assert_eq!(call_count(&snapshot(&first, root), root), 2);
    assert_eq!(engine.projects.roots(), vec![root.to_path_buf()]);
}

#[test]
fn rit_aliases_and_subfolders_of_one_project_share_its_history_under_its_resolved_root() {
    if opted_in("tool_explore_session_isolation::rit_aliases_and_subfolders_of_one_project_share_its_history_under_its_resolved_root") {
        return;
    }
    let repo = IndexedRepo::new("explore-session-alias", &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)]);
    let root = repo.root();
    let s = session(&engine(), root);
    explore(&s, root, "alphaFlow");
    let aliased = ask(&s, "codegraph_explore", json!({"projectPath": root.join("src").join(".."), "query": BOTH}));
    assert_eq!(pointed_at(&aliased.text), ["src/alpha.ts"], "{}", aliased.text);
    assert!(aliased.text.contains("beta-body") && !aliased.text.contains("alpha-body"), "{}", aliased.text);
    let inside = ask(&s, "codegraph_explore", json!({"projectPath": root.join("src"), "query": BOTH}));
    assert_eq!(pointed_at(&inside.text).len(), 1, "{}", inside.text);
    let status = snapshot(&s, root);
    assert_eq!(status["projects"].as_array().map(Vec::len), Some(1), "{status}");
    assert_eq!(call_count(&status, root), 3);
}

#[test]
fn rit_two_projects_under_one_anchor_keep_separate_histories() {
    if opted_in("tool_explore_session_isolation::rit_two_projects_under_one_anchor_keep_separate_histories") {
        return;
    }
    let base = TempDir::new("explore-session-projects");
    for project in ["a", "b"] {
        index_at(&base.path.join(project), &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)]);
    }
    let (a, b) = (base.path.join("a"), base.path.join("b"));
    let s = session(&engine(), &base.path);
    explore(&s, &a, BOTH);
    assert_eq!(pointed_at(&explore(&s, &a, BOTH).text).len(), 1);
    let other = explore(&s, &b, BOTH);
    assert!(pointed_at(&other.text).is_empty(), "{}", other.text);
    assert!(other.text.contains("alpha-body") && other.text.contains("beta-body"), "{}", other.text);
    let status = snapshot(&s, &base.path);
    assert_eq!(call_count(&status, &a), 2);
    assert_eq!(call_count(&status, &b), 1);
    assert!(project_of(&status, &base.path).is_none(), "{status}");
}
