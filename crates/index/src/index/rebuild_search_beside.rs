//! `rebuild_search_beside`: rebuild the search sidecar on a second store reader while other work runs.

use std::cell::Cell;
use std::sync::mpsc;

use super::{IndexPhase, IndexProgress};
use crate::{rebuild_search_nodes, stamp_batch};
use ::search::SearchSink;
use ::store::Store;

/// Runs `during` on this thread, handing it `progress`, while a scoped thread rebuilds `search` from every node a
/// second reader of `store`'s file holds (`Store::open_reader`, `rebuild_search_nodes`). When `during` returns, the
/// join waits until the thread ends (its channel of file reads and sidecar progress reports closes when the rebuild
/// returns), so it waits through the whole rebuild: each wake, for one or more of them since the last, is one pulse to
/// `progress`; the thread is then joined (re-raising its panic). Returns `during`'s value with the sidecar's warning.
/// When the rebuild succeeded, the stamp is taken on `store` after `during` returns (`stamp_batch`), so it is the
/// revision `during`'s writes leave: a full index stamps the revision its vocabulary prune leaves (fork
/// `src/index.ts`:858-865). Nothing after the parse writes node rows, so the reader's nodes are the ones a serial
/// rebuild after `during` would read. When no reader opens (`Store::open_reader` refuses the file: not a file, not a
/// readable index, an overlay, or busy), `during` runs first and then the rebuild on this thread, pulsing once per file
/// read and per sidecar progress report, with no warning for the reader.
///
/// A pulse is a report of the phase already shown (`phase`, as the caller last reported it) with current and total 0
/// and no file, and nothing when no phase was reported: cli-index's verbose printer prints nothing for current 0 of
/// total 0 in an unchanged phase and its phase line prints only on a phase change, while a repeat of an N of N report
/// would reprint its 100% line.
pub(crate) fn rebuild_search_beside<T>(
    store: &Store,
    search: &mut (dyn SearchSink + Send),
    progress: &mut dyn FnMut(&IndexProgress),
    phase: &Cell<Option<IndexPhase>>,
    during: impl FnOnce(&mut dyn FnMut(&IndexProgress)) -> T,
) -> (T, Option<String>) {
    let Ok(reader) = Store::open_reader(store.path()) else {
        let value = during(&mut *progress);
        let rebuilt = rebuild_search_nodes(store, search, &mut || pulse(progress, phase));
        return (value, rebuilt.or_else(|| stamp_batch(store, search)));
    };
    let sidecar = &mut *search;
    let (value, rebuilt) = std::thread::scope(|scope| {
        let (read, reads) = mpsc::channel::<()>();
        let rebuild = scope.spawn(move || {
            rebuild_search_nodes(&reader, sidecar, &mut || {
                let _ = read.send(());
            })
        });
        let value = during(&mut *progress);
        while reads.recv().is_ok() {
            reads.try_iter().for_each(drop);
            pulse(progress, phase);
        }
        let rebuilt = rebuild.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic));
        (value, rebuilt)
    });
    (value, rebuilt.or_else(|| stamp_batch(store, search)))
}

/// One pulse: a report of `phase`'s phase with no count, or nothing when no phase was reported yet.
fn pulse(progress: &mut dyn FnMut(&IndexProgress), phase: &Cell<Option<IndexPhase>>) {
    if let Some(phase) = phase.get() {
        progress(&IndexProgress { phase, current: 0, total: 0, current_file: None });
    }
}
