//! Heal oversized WALs through PersistenceKit, sharing in-flight heals by path equality without canonicalization.

use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
use std::panic::catch_unwind;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(test)]
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Condvar, LazyLock, Mutex, PoisonError};
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

#[cfg(test)]
use persistence_kit::SqliteStorage;

use crate::store::database::base::kit_storage::kit_storage;

use super::storage_wal_bytes::storage_wal_bytes;
#[cfg(test)]
use super::truncate_outcome::TruncateOutcome;
use super::truncate_wal::truncate_wal;
use super::wal_heal_report::WalHealReport;

struct Flight {
    report: Mutex<Option<WalHealReport>>,
    done: Condvar,
    #[cfg(test)]
    waiters: AtomicUsize,
    #[cfg(test)]
    passes: Mutex<Vec<(Instant, Instant)>>,
    #[cfg(test)]
    checkpoint: fn(&SqliteStorage) -> TruncateOutcome,
    #[cfg(test)]
    gate: Mutex<Option<Gate>>,
}

/// The worker's side of a test's rendezvous: it reports the pass it finished, then waits to be released.
#[cfg(test)]
type Gate = (SyncSender<usize>, Receiver<()>);

static FLIGHTS: LazyLock<Mutex<HashMap<PathBuf, Arc<Flight>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[cfg(test)]
static LAST_PASSES: LazyLock<Mutex<HashMap<PathBuf, Vec<(Instant, Instant)>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
#[cfg(test)]
static REFUSE_NEXT: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(|| Mutex::new(HashSet::new()));
#[cfg(test)]
static GATES: LazyLock<Mutex<HashMap<PathBuf, Gate>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

const NO_HEAL: WalHealReport = WalHealReport {
    healed: false,
    before_bytes: 0,
    after_bytes: 0,
};

/// Heal only an oversized WAL. Concurrent callers for this path wait for the same report;
/// busy or refused checkpoints leave the next writer open to retry instead of failing the open.
pub(in crate::store::database) fn heal_oversized_wal(path: &Path, threshold: u64) -> WalHealReport {
    let mut flights = FLIGHTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(flight) = flights.get(path).cloned() {
        drop(flights);
        let mut report = flight.report.lock().unwrap_or_else(PoisonError::into_inner);
        #[cfg(test)]
        flight.waiters.fetch_add(1, Ordering::SeqCst);
        loop {
            if let Some(report) = *report {
                #[cfg(test)]
                flight.waiters.fetch_sub(1, Ordering::SeqCst);
                return report;
            }
            report = flight.done.wait(report).unwrap_or_else(PoisonError::into_inner);
        }
    }
    // This is the store's NoIndex path check, not a read of the Kit's files. The Kit creates missing files.
    if !path.is_file() {
        return NO_HEAL;
    }
    let flight = Arc::new(Flight {
        report: Mutex::new(None),
        done: Condvar::new(),
        #[cfg(test)]
        waiters: AtomicUsize::new(0),
        #[cfg(test)]
        passes: Mutex::new(Vec::new()),
        #[cfg(test)]
        checkpoint: if REFUSE_NEXT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(path)
        {
            |_| TruncateOutcome::Refused
        } else {
            truncate_wal
        },
        #[cfg(test)]
        gate: Mutex::new(
            GATES
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(path),
        ),
    });
    flights.insert(path.to_path_buf(), Arc::clone(&flight));
    drop(flights);

    // Even an unexpected Kit panic must publish a result and release the other callers.
    let report = catch_unwind(|| run_heal(path, threshold, &flight)).unwrap_or(NO_HEAL);
    let mut flights = FLIGHTS.lock().unwrap_or_else(PoisonError::into_inner);
    #[cfg(test)]
    LAST_PASSES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(
            path.to_path_buf(),
            std::mem::take(&mut *flight.passes.lock().unwrap_or_else(PoisonError::into_inner)),
        );
    *flight.report.lock().unwrap_or_else(PoisonError::into_inner) = Some(report);
    flights.remove(path);
    drop(flights);
    flight.done.notify_all();
    report
}

/// Observe a live flight without timing assumptions; absent paths have no cached report.
#[cfg(test)]
pub(super) fn flight_waiters(path: &Path) -> Option<usize> {
    FLIGHTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(path)
        .map(|flight| flight.waiters.load(Ordering::SeqCst))
}

/// Each pass's (start, end) in the last finished flight for this path; no unfinished flight overwrites it. A pass
/// starts just before its checkpoint and ends after any gate, so the gap to the next start holds the size check,
/// the backoff and any scheduling delay, never a checkpoint or a gate wait: at least 300 ms when the backoff runs.
#[cfg(test)]
pub(super) fn last_heal_passes(path: &Path) -> Option<Vec<(Instant, Instant)>> {
    LAST_PASSES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(path)
        .cloned()
}

/// Inject a refusal into only the next flight for this path, leaving parallel tests' paths untouched.
#[cfg(test)]
pub(super) fn refuse_next_heal(path: &Path) {
    REFUSE_NEXT
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.to_path_buf());
}

/// Hold the next flight for this path after its first pass: the worker sends 0 to the returned receiver, then waits
/// for a send on (or the drop of) the returned sender. Taken by that flight alone, so parallel tests' paths are untouched.
#[cfg(test)]
pub(super) fn pause_after_first_pass(path: &Path) -> (Receiver<usize>, SyncSender<()>) {
    let (reached_tx, reached_rx) = sync_channel(1);
    let (release_tx, release_rx) = sync_channel(1);
    GATES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(path.to_path_buf(), (reached_tx, release_rx));
    (reached_rx, release_tx)
}

/// Block at the flight's gate after pass 0. A test that has gone away drops its ends, so recv errors and the worker
/// carries on: the gate cannot deadlock the heal.
#[cfg(test)]
fn hold_at_gate(flight: &Flight, pass: usize) {
    if pass != 0 {
        return;
    }
    let gate = flight.gate.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some((reached, release)) = gate {
        if reached.send(pass).is_ok() {
            let _ = release.recv();
        }
    }
}

fn run_heal(path: &Path, threshold: u64, _flight: &Flight) -> WalHealReport {
    // The worker's connection uses the fork's 2 s TRUNCATE busy timeout, independent of the writer's timeout.
    let Ok(storage) = kit_storage(path, 2.0) else {
        return NO_HEAL;
    };
    let before_bytes = storage_wal_bytes(&storage);
    if before_bytes <= threshold {
        return WalHealReport {
            healed: false,
            before_bytes,
            after_bytes: before_bytes,
        };
    }
    for attempt in 0..3 {
        if attempt > 0 {
            // Brief contention may clear between passes; the next open retries if all three stay busy.
            std::thread::sleep(Duration::from_millis(300));
        }
        #[cfg(test)]
        let started = Instant::now();
        #[cfg(not(test))]
        let _ = truncate_wal(&storage);
        #[cfg(test)]
        {
            let _ = (_flight.checkpoint)(&storage);
            hold_at_gate(_flight, attempt);
            _flight
                .passes
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((started, Instant::now()));
        }
        if storage_wal_bytes(&storage) <= threshold {
            break;
        }
    }
    let after_bytes = storage_wal_bytes(&storage);
    if std::env::var_os("CODEGRAPH_WAL_VALVE_DEBUG").is_some() {
        eprintln!(
            "[wal-heal] oversized WAL at open: {}MB -> {}MB",
            (before_bytes as f64 / 1_048_576.0).round(),
            (after_bytes as f64 / 1_048_576.0).round()
        );
    }
    WalHealReport {
        healed: after_bytes < before_bytes,
        before_bytes,
        after_bytes,
    }
}
