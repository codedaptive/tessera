//! The server's ensure gate and the lifecycle guidance a call must answer before its handler runs.

use ::server_core::protocol::building_note::building_note;
use ::server_core::protocol::insert_bounded::insert_bounded;
use super::needs_builder_ensure::needs_builder_ensure;
use ::server_core::anchor::git_root_by_stat;
use ::server_core::anchor::select_index_root_for_call;
use ::server_core::protocol::unbuilt_directory_note::unbuilt_directory_note;
use ::server_core::protocol::unseeded_worktree_note::unseeded_worktree_note;
use crate::builder::ProjectEnsureOutcome;
use crate::engine::Engine;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::REBUILD_LOCK_FILE;
use std::path::Path;

/// None lets the handler run. Building is an immediate success-shaped note unless a decoded rebuild.pid
/// record at the outcome root has mode `rebuild`. That bypass preserves remembered guidance and continues
/// disk selection, then guidance or the handler. Remembered guidance applies only if selection still finds
/// no own index after ensure: the builder can create one during that call even while answering None.
pub(super) fn seed_worktree_index(engine: &Engine, project_path: &Path, anchor_root: &Path) -> Option<String> {
    let builder = engine.builder.as_deref()?;
    let selected = select_index_root_for_call(project_path, true);
    if needs_builder_ensure(engine, builder, project_path, selected.as_deref()) {
        let outcome = builder.ensure(project_path, anchor_root);
        if let ProjectEnsureOutcome::Building { root } = &outcome {
            if !read_writer_lock(root, REBUILD_LOCK_FILE).is_some_and(|lock| lock.mode == "rebuild") {
                return Some(building_note(root));
            }
            // A bypassed explicit rebuild does not update or clear either remembered map.
        } else {
            let (worktree, unbuilt) = match outcome {
                ProjectEnsureOutcome::None { unbuilt: Some(unbuilt), .. } => (None, Some(unbuilt)),
                ProjectEnsureOutcome::None { worktree, unbuilt: None } => {
                    (worktree.or_else(|| git_root_by_stat(project_path)), None)
                }
                ProjectEnsureOutcome::Ready { .. } => (None, None),
                ProjectEnsureOutcome::Building { .. } => unreachable!(),
            };
            let mut guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(unbuilt) = unbuilt {
                insert_bounded(&mut guidance.unbuilt_directories, project_path.to_path_buf(), unbuilt);
            } else {
                guidance.unbuilt_directories.remove(project_path);
            }
            if let Some(worktree) = worktree {
                insert_bounded(&mut guidance.unseeded_worktrees, project_path.to_path_buf(), worktree);
            } else {
                guidance.unseeded_worktrees.remove(project_path);
            }
        }
    }
    if select_index_root_for_call(project_path, true).is_some() {
        return None;
    }
    let guidance = engine.builder_guidance.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(unbuilt) = guidance.unbuilt_directories.get(project_path) {
        return Some(unbuilt_directory_note(project_path, &unbuilt.root, unbuilt.unsafe_reason.as_deref()));
    }
    guidance.unseeded_worktrees.get(project_path).map(|worktree| unseeded_worktree_note(project_path, worktree))
}
