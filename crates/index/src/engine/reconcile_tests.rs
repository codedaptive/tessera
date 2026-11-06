use super::engine_test_support::put;
use super::reconcile::reconcile;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_plan::SyncPlan;
use ::source_files::hash_content;
use ::repo_state::git::fake_git::temp_dir;

fn candidate(path: &str, hash: Option<String>, in_scope: bool) -> SyncCandidate {
    SyncCandidate { path: path.into(), tracked_hash: hash, in_scope }
}

#[test]
fn verdicts_are_gathered_in_candidate_order_on_several_threads() {
    let root = temp_dir("reconcile");
    for name in ["a.rs", "b.rs", "c.rs", "d.rs"] {
        put(&root, name, &format!("fn {}() {{}}\n", &name[..1]));
    }
    std::fs::create_dir_all(root.join("e.rs")).unwrap();
    let stale = Some(hash_content("old"));
    let candidates = [
        candidate("a.rs", None, true),
        candidate("b.rs", stale.clone(), true),
        candidate("c.rs", Some(hash_content("fn c() {}\n")), true),
        candidate("d.rs", None, true),
        candidate("e.rs", stale.clone(), true),
        candidate("gone.rs", stale, true),
    ];
    let plan = reconcile(&root, &candidates, 3, 2);
    let unreadable = plan.unreadable.iter().map(|(p, _)| p.as_str()).collect::<Vec<_>>();
    assert_eq!(unreadable, ["e.rs"]);
    let expected = SyncPlan {
        added: vec!["a.rs".into(), "d.rs".into()],
        modified: vec!["b.rs".into()],
        removed: vec!["gone.rs".into()],
        unchanged: 1,
        unreadable: plan.unreadable.clone(),
    };
    assert_eq!(plan, expected);
}
