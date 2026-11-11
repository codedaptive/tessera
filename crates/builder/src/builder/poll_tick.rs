//! `poll_tick`: one pass of the poll thread over the holds.

use std::path::Path;
use std::time::Instant;

use super::freshness_of::freshness_of;
use super::hold_phase::HoldPhase;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::BuilderFreshness;
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;
use crate::JobKind;

/// Reads each open hold's watcher state and returns the ones that differ from the last pushed (recorded as pushed;
/// the caller sends them), so an unchanged state goes out once. A hold whose `writer.pid` another process owns, or
/// whose root a rebuild holds, is tried again once its `next_try` is at or before `now`: while a rebuild holds the
/// root (`RebuildFences::rebuild_held`) or the owner lives, the next try is `own_retry` later and no job is queued,
/// so `builder.log` does not fill with retries; otherwise its `open` is queued again. A hold still opening, failed or
/// released is skipped.
pub(super) fn poll_tick(shared: &ServiceShared, now: Instant) -> Vec<BuilderFreshness> {
    let own_retry = shared.options.timing.own_retry;
    let mut state = shared.lock();
    let (mut pushes, mut opens) = (Vec::new(), Vec::new());
    let ServiceState { holds, fences, .. } = &mut *state;
    for (key, hold) in holds.iter_mut().filter(|(_, hold)| !hold.closed) {
        match hold.phase {
            HoldPhase::Opening | HoldPhase::Failed(_) => continue,
            HoldPhase::Foreign { next_try } if now >= next_try => {
                if fences.rebuild_held(Path::new(key)) || other_writer_lives(key) {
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
        let fresh = freshness_of(key, hold);
        if hold.last_pushed.as_ref() != Some(&fresh) {
            hold.last_pushed = Some(fresh.clone());
            pushes.push(fresh);
        }
    }
    let mut failed = Vec::new();
    for key in opens {
        if let Err(e) = state.queue.enqueue(JobKind::Open, &key, &[]) {
            failed.push(format!("could not take over {key}: {e}"));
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

/// Whether `writer.pid` of `root` names another live process.
fn other_writer_lives(root: &str) -> bool {
    read_writer_lock(Path::new(root), WRITER_LOCK_FILE)
        .is_some_and(|holder| holder.pid != std::process::id() && is_process_alive(holder.pid))
}
