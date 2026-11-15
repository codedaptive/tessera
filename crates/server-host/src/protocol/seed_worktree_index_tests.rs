use super::seed_worktree_index::seed_worktree_index;
use super::session_builder_support_tests::{building_text, marker, none, unbuilt_text, Harness};
use ::server_core::anchor::resolve_repo_anchor;
use ::server_core::protocol::ToolRegistry;
use crate::builder::ProjectEnsureOutcome;
use crate::builder::UnbuiltDirectory;
use crate::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::host_lock::writer::writer_pid_path;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use ::shared::test_repo::TempDir;
use serde_json::json;

#[test]
fn no_builder_leaves_dispatch_unchanged_without_recording_guidance() {
    let tmp = TempDir::new("seed-gate-no-builder");
    let engine = Engine::new(ToolRegistry::new(), OpenProjects::new(open_fake_project(), None));
    assert_eq!(seed_worktree_index(&engine, &tmp.join("missing"), &resolve_repo_anchor(&tmp.path)), None);
    let notes = engine.builder_guidance.lock().unwrap();
    assert!(notes.unbuilt_directories.is_empty());
    assert!(notes.unseeded_worktrees.is_empty());
}

#[test]
fn rit_building_does_not_clear_notes_and_explicit_rebuild_bypasses_only_the_building_note() {
    let tmp = TempDir::new("seed-gate-building-memory");
    let path = tmp.join("path");
    let h = Harness::new(&tmp.path, None);
    h.outcome(ProjectEnsureOutcome::None {
        worktree: Some(tmp.join("ignored")),
        unbuilt: Some(UnbuiltDirectory { root: tmp.path.clone(), unsafe_reason: None }),
    });
    let note = unbuilt_text(&path, &tmp.path, None);
    assert_eq!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)), Some(note.clone()));
    h.outcome(ProjectEnsureOutcome::Building { root: tmp.path.clone() });
    assert_eq!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)), Some(building_text(&tmp.path)));
    let lock = writer_pid_path(&tmp.path, REBUILD_LOCK_FILE);
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(lock, json!({"pid": std::process::id(), "mode": "rebuild"}).to_string()).unwrap();
    assert_eq!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)), Some(note));
    marker(&tmp.path);
    assert_eq!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)), None);
}

#[test]
fn rit_fieldless_none_clears_plain_directory_guidance_in_the_shared_engine() {
    let tmp = TempDir::new("seed-gate-clear");
    let path = tmp.join("missing");
    let h = Harness::new(&tmp.path, None);
    h.outcome(ProjectEnsureOutcome::None { worktree: Some(tmp.path.clone()), unbuilt: None });
    assert!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)).is_some());
    h.outcome(none());
    assert_eq!(seed_worktree_index(&h.engine, &path, &resolve_repo_anchor(&tmp.path)), None);
    let notes = h.engine.builder_guidance.lock().unwrap();
    assert!(notes.unbuilt_directories.is_empty());
    assert!(notes.unseeded_worktrees.is_empty());
}
