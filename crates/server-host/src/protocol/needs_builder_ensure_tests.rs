use super::needs_builder_ensure::needs_builder_ensure;
use ::server_core::anchor::select_index_root_for_call;
use super::session_builder_support_tests::{fresh, marker, Harness};
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;

mod integration {
    use super::*;

    #[test]
    fn zit_only_a_selected_open_held_unfenced_index_can_skip_ensure() {
        let tmp = TempDir::new("needs-ensure-states");
        let root = init_repo(&tmp.join("repo"));
        let h = Harness::new(&root, None);
        let needs = || {
            let selected = select_index_root_for_call(&root, true);
            needs_builder_ensure(&h.engine, h.builder.as_ref(), &root, selected.as_deref())
        };
        assert!(needs());
        marker(&root);
        *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
        assert!(needs());
        drop(h.engine.projects.open(&root).unwrap());
        assert!(!needs());
        let mut degraded = fresh(&root);
        degraded.watching = false;
        degraded.degraded_reason = Some("watch limit".into());
        degraded.recovering = true;
        *h.builder.fresh.lock().unwrap() = Some(degraded);
        assert!(!needs());
        *h.builder.fresh.lock().unwrap() = None;
        assert!(needs());
        *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
        std::fs::write(writer_pid_path(&root, REBUILD_LOCK_FILE), b"not JSON").unwrap();
        assert!(needs());
    }

    #[test]
    fn zit_a_linked_worktrees_git_entry_requires_ensure_even_when_the_borrowed_index_is_held() {
        let tmp = TempDir::new("needs-ensure-borrowed");
        let root = init_repo(&tmp.join("main"));
        let linked = root.join("linked");
        add_worktree(&root, &linked);
        marker(&root);
        let h = Harness::new(&root, None);
        drop(h.engine.projects.open(&root).unwrap());
        *h.builder.fresh.lock().unwrap() = Some(fresh(&root));
        let path = linked.join("src");
        let selected = select_index_root_for_call(&path, true);
        assert_eq!(selected.as_deref(), Some(root.as_path()));
        assert!(needs_builder_ensure(&h.engine, h.builder.as_ref(), &path, selected.as_deref()));
    }
}
