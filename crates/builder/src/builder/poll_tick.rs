//! `poll_tick`: one pass of the poll thread over the holds.

use std::path::Path;
use std::time::Instant;

use super::freshness_of::freshness_of;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use super::BuilderFreshness;
use crate::folder::{is_rebuild_in_progress_in, read_writer_lock_in};
use crate::JobKind;
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::WRITER_LOCK_FILE;

/// Reads each open hold's watcher state and returns the ones that differ from the last pushed, each with its hold's
/// folder (recorded as pushed; the caller sends them), so an unchanged state goes out once. A hold whose `writer.pid`
/// (its folder's) another process owns, or whose root a rebuild holds in that folder, is tried again once its
/// `next_try` is at or before `now`: while a rebuild holds the root (`is_rebuild_in_progress_in`: another live
/// process's `rebuild.pid`) or the owner lives, the next try is `own_retry`
/// later and no job is queued, so `builder.log` does not fill with retries; otherwise its `open` is queued again. A
/// hold still opening, failed or released is skipped.
pub(super) fn poll_tick(shared: &ServiceShared, now: Instant) -> Vec<(BuilderFreshness, Option<String>)> {
    let own_retry = shared.options.timing.own_retry;
    let mut state = shared.lock();
    let (mut pushes, mut opens) = (Vec::new(), Vec::new());
    for (key, hold) in state.holds.iter_mut().filter(|(_, hold)| !hold.closed) {
        match hold.phase {
            HoldPhase::Opening | HoldPhase::Failed(_) => continue,
            HoldPhase::Foreign { next_try } if now >= next_try => {
                if is_rebuild_in_progress_in(Path::new(&key.root), key.folder.as_deref()) || other_writer_lives(key) {
                    hold.phase = HoldPhase::Foreign { next_try: now + own_retry };
                } else {
                    hold.phase = HoldPhase::Opening;
                    hold.caught_up = false;
                    opens.push(key.clone());
                    continue;
                }
            }
            HoldPhase::Held | HoldPhase::Foreign { .. } => {}
        }
        let fresh = freshness_of(&key.root, hold);
        if hold.last_pushed.as_ref() != Some(&fresh) {
            hold.last_pushed = Some(fresh.clone());
            pushes.push((fresh, key.folder.clone()));
        }
    }
    let mut failed = Vec::new();
    for key in opens {
        if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
            failed.push(format!("could not take over {}: {e}", key.root));
            if let Some(hold) = state.holds.get_mut(&key) {
                hold.phase = HoldPhase::Foreign { next_try: now + own_retry };
                hold.caught_up = true;
            }
        }
    }
    drop(state);
    shared.notify();
    failed.iter().for_each(|line| shared.log(line));
    pushes
}

/// Whether `writer.pid` of `key`'s root in its folder names another live process.
fn other_writer_lives(key: &HoldKey) -> bool {
    read_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE)
        .is_some_and(|holder| holder.pid != std::process::id() && is_process_alive(holder.pid))
}
