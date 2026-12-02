use super::BuilderRequest;
use crate::registry::ProjectKind;

#[test]
fn every_op_gives_its_id() {
    let requests = [
        BuilderRequest::Ensure { id: 1, project_path: "/p".into(), anchor_root: None },
        BuilderRequest::CaughtUp { id: 2, root: "/p".into() },
        BuilderRequest::Sync { id: 3, root: "/p".into() },
        BuilderRequest::Release { id: 4, root: "/p".into() },
        BuilderRequest::SeedWorktree { id: 5, project_path: "/p".into() },
        BuilderRequest::SyncPaths { id: 6, root: "/p".into(), paths: vec!["src/a.rs".into()] },
        BuilderRequest::Register { id: 7, root: "/p".into(), base: "/b".into(), kind: ProjectKind::Overlay },
    ];
    let ids: Vec<u64> = requests.iter().map(BuilderRequest::id).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7]);
}

#[test]
fn clean_up_queue_gives_its_id() {
    assert_eq!(BuilderRequest::CleanUpQueue { id: 9 }.id(), 9);
}

#[test]
fn run_maintenance_gives_its_id() {
    assert_eq!(BuilderRequest::RunMaintenance { id: 11 }.id(), 11);
}
