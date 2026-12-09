use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::super::builder_test_support::{indexed_repo, service, service_with, LONG};
use super::super::caught_up::caught_up;
use super::super::hold_root::hold_root;
use super::super::root_key::root_key;
use super::super::service_shared::ServiceShared;
use super::super::service_state::ServiceState;
use super::super::sync_root::sync_root;
use super::run_maintenance::run_maintenance;
use super::{MaintenanceReport, StepOutcome};
use crate::BuilderQueueError;
use crate::JobKind;
use ::watch_sync::WatchSyncError;
use crate::MAINTENANCE_ROOT;

type KitSeam = Arc<dyn Fn() -> Result<String, String> + Send + Sync>;

/// The five steps of a window with nothing held, in spec-17 order.
const STEPS: [&str; 5] =
    ["maintain-clean-up", "maintain-truncate-wal", "maintain-remove-gone", "maintain-pins", "maintain-kit-release"];

fn names(report: &MaintenanceReport) -> Vec<&str> {
    report.steps.iter().map(|step| step.step.as_str()).collect()
}

/// A Kit release seam answering `kit <n>` on its n-th call. The first call says it has begun on the returned
/// receiver and then waits for the returned sender (at most `LONG`), so it keeps the job runner busy meanwhile.
fn blocking_kit() -> (KitSeam, Receiver<()>, Sender<()>) {
    let (began, entered) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (began, released, calls) = (Mutex::new(began), Mutex::new(released), AtomicUsize::new(0));
    let seam: KitSeam = Arc::new(move || {
        let call = calls.fetch_add(1, Ordering::SeqCst) + 1;
        if call == 1 {
            let _ = began.lock().unwrap().send(());
            let _ = released.lock().unwrap().recv_timeout(LONG);
        }
        Ok(format!("kit {call}"))
    });
    (seam, entered, release)
}

/// Waits on the service's change announcements until `check` holds for its state, at most `LONG`; whether it did.
fn wait_state(shared: &ServiceShared, check: impl Fn(&ServiceState) -> bool) -> bool {
    let deadline = Instant::now() + LONG;
    let mut state = shared.lock();
    while !check(&state) {
        let now = Instant::now();
        if now >= deadline {
            return false;
        }
        state = shared.wait(state, deadline - now);
    }
    true
}

fn maintenance_waiting(state: &ServiceState) -> usize {
    state.queue.state().waiting.iter().filter(|job| job.kind.is_maintenance()).count()
}

mod integration {
    use super::*;

    #[test]
    fn rit_the_window_reports_each_step_in_order_with_one_truncate_per_held_root() {
        let (first, second) = (indexed_repo("maintenance-held-a"), indexed_repo("maintenance-held-b"));
        let (service, recorded) = service_with("maintenance-held", |options| {
            options.kit_releases = Arc::new(|| Ok("kit fine".into()));
        });
        let keys = [root_key(&first), root_key(&second)];
        hold_root(&service.shared, &first, None);
        caught_up(&service.shared, &keys[0], None);
        hold_root(&service.shared, &second, None);
        caught_up(&service.shared, &keys[1], None);

        let report = run_maintenance(&service.shared).unwrap();

        assert_eq!(
            names(&report),
            [STEPS[0], STEPS[1], STEPS[1], STEPS[2], STEPS[3], STEPS[4]],
            "one truncate entry per held root, in spec-17 order"
        );
        let mut truncated: Vec<String> = report.steps[1..3].iter().map(|step| step.root.clone().unwrap()).collect();
        truncated.sort();
        let mut held = keys.to_vec();
        held.sort();
        assert_eq!(truncated, held, "each truncate entry names its canonical root");
        for step in &report.steps[1..3] {
            assert_eq!(step.outcome, StepOutcome::Done("TRUNCATE checkpoint ran".into()));
        }
        assert!(report.steps.iter().filter(|step| step.step != STEPS[1]).all(|step| step.root.is_none()));
        assert_eq!(report.steps[0].outcome, StepOutcome::Done("removed 0 finished rows".into()));
        assert_eq!(report.steps[3].outcome, StepOutcome::Done("tore down 0 gone roots, released 0 vanished held roots".into()));
        assert!(matches!(report.steps[4].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[4]);
        assert_eq!(report.steps[5].outcome, StepOutcome::Done("kit fine".into()));

        let lines = recorded.jobs.all();
        for key in &keys {
            let ended = format!(" job end maintain-truncate-wal {key} ok");
            assert!(lines.iter().any(|line| line.ends_with(&ended)), "{key} truncated as a job: {lines:?}");
        }
        let cleaned = format!(" job end maintain-clean-up {MAINTENANCE_ROOT} ok");
        assert!(lines.iter().any(|line| line.ends_with(&cleaned)), "{lines:?}");
    }

    #[test]
    fn with_no_held_root_the_truncate_entry_is_done_without_a_job() {
        let (service, recorded) = service("maintenance-none-held");
        let report = run_maintenance(&service.shared).unwrap();
        assert_eq!(names(&report), STEPS);
        assert_eq!(report.steps[1].root, None);
        assert_eq!(report.steps[1].outcome, StepOutcome::Done("no index is held by the builder".into()));
        let lines = recorded.jobs.all();
        assert!(!lines.iter().any(|line| line.contains(" maintain-truncate-wal ")), "no truncate job ran: {lines:?}");
    }

    #[test]
    fn a_failed_or_not_available_step_does_not_stop_the_steps_after_it() {
        let (service, recorded) = service_with("maintenance-failed-kit", |options| {
            options.kit_releases = Arc::new(|| Err("acme: git unavailable".into()));
        });
        let report = run_maintenance(&service.shared).expect("a failed step is reported, not returned");
        assert_eq!(names(&report), STEPS);
        assert_eq!(report.steps[2].outcome, StepOutcome::Done("tore down 0 gone roots, released 0 vanished held roots".into()));
        assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);
        assert_eq!(report.steps[4].outcome, StepOutcome::Failed("acme: git unavailable".into()));
        let ends = recorded.jobs.all().iter().filter(|line| line.contains(" job end maintain-")).count();
        assert_eq!(ends, 4, "clean-up, remove-gone, pins and Kit release each ran as a job");
    }

    #[test]
    fn a_failed_kit_job_records_its_failure_and_the_later_cleanup_still_runs() {
        let (service, recorded) = service_with("maintenance-failed-before-cleanup", |options| {
            options.kit_releases = Arc::new(|| Err("acme: git unavailable".into()));
        });
        let shared = &service.shared;
        let (failed, cleanup) = {
            let mut state = shared.lock();
            let failed = state.queue.enqueue(JobKind::MaintainKitRelease, MAINTENANCE_ROOT, None, &[]).unwrap();
            let cleanup = state.queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, None, &[]).unwrap();
            state.waiters.insert(failed.clone(), 1);
            state.waiters.insert(cleanup.clone(), 1);
            (failed, cleanup)
        };
        shared.notify();
        assert!(wait_state(shared, |state| state.outcomes.contains_key(&failed) && state.outcomes.contains_key(&cleanup)));
        let state = shared.lock();
        assert_eq!(state.outcomes.get(&failed), Some(&Err(WatchSyncError::Failed("acme: git unavailable".into()))));
        assert_eq!(state.maintenance.get(&failed), Some(&StepOutcome::Failed("acme: git unavailable".into())));
        assert_eq!(state.outcomes.get(&cleanup), Some(&Ok(None)));
        assert_eq!(state.maintenance.get(&cleanup), Some(&StepOutcome::Done("removed 0 finished rows".into())));
        assert_eq!(state.queue.clean_ups, 1, "the later cleanup actually ran");
        let tails: Vec<String> = recorded.jobs.all().iter().map(|line| line.split_once(' ').unwrap().1.to_string()).collect();
        assert_eq!(tails, [
            format!("job start maintain-kit-release {MAINTENANCE_ROOT}"),
            format!("job end maintain-kit-release {MAINTENANCE_ROOT} failed: acme: git unavailable"),
            format!("job start maintain-clean-up {MAINTENANCE_ROOT}"),
            format!("job end maintain-clean-up {MAINTENANCE_ROOT} ok"),
        ]);
    }

    #[test]
    fn two_concurrent_windows_each_get_their_own_report_and_leave_nothing_kept() {
        let (kit, entered, release) = blocking_kit();
        let (service, _) = service_with("maintenance-concurrent", |options| options.kit_releases = kit);
        let shared = &service.shared;
        let (first, second) = std::thread::scope(|scope| {
            let first = scope.spawn(|| run_maintenance(shared));
            entered.recv_timeout(LONG).expect("the first window reaches its Kit release step");
            let second = scope.spawn(|| run_maintenance(shared));
            assert!(wait_state(shared, |state| maintenance_waiting(state) == 4), "the second window's jobs wait");
            release.send(()).unwrap();
            (first.join().unwrap().unwrap(), second.join().unwrap().unwrap())
        });
        assert_eq!(names(&first), STEPS);
        assert_eq!(names(&second), STEPS);
        assert_eq!(first.steps[4].outcome, StepOutcome::Done("kit 1".into()));
        assert_eq!(second.steps[4].outcome, StepOutcome::Done("kit 2".into()));
        let state = shared.lock();
        assert!(state.waiters.is_empty(), "{:?}", state.waiters);
        assert!(state.outcomes.is_empty(), "{:?}", state.outcomes);
        assert!(state.maintenance.is_empty(), "{:?}", state.maintenance);
    }

    #[test]
    fn stopping_while_a_window_waits_returns_an_error_and_releases_all_of_its_registrations() {
        let (kit, entered, release) = blocking_kit();
        let (service, _) = service_with("maintenance-interrupted", |options| options.kit_releases = kit);
        let shared = service.shared.clone();
        let ids = std::thread::scope(|scope| {
            let first = scope.spawn(|| run_maintenance(&shared));
            entered.recv_timeout(LONG).expect("the first window holds the runner in its Kit release step");
            let waiting = scope.spawn(|| run_maintenance(&shared));
            assert!(wait_state(&shared, |state| maintenance_waiting(state) == 4), "the interrupted window's jobs wait");
            let ids: Vec<String> = shared.lock().queue.state().waiting.iter().map(|job| job.id.clone()).collect();
            let stopping = scope.spawn(|| service.stop(LONG));
            assert!(wait_state(&shared, |state| state.stopping), "stop wakes the waiting window");
            assert_eq!(waiting.join().unwrap(), Err(WatchSyncError::Failed("the index builder is stopping".into())));
            release.send(()).unwrap();
            let _ = first.join().unwrap();
            stopping.join().unwrap();
            ids
        });
        assert!(wait_state(&shared, |state| state.runner_done), "the outstanding job settled");
        let state = shared.lock();
        assert_eq!(ids.len(), 4);
        for id in &ids {
            assert!(!state.waiters.contains_key(id), "registration left for {id}");
            assert!(!state.outcomes.contains_key(id), "outcome left for {id}");
            assert!(!state.maintenance.contains_key(id), "maintenance outcome left for {id}");
        }
        assert!(state.waiters.is_empty(), "{:?}", state.waiters);
        assert!(state.outcomes.is_empty(), "{:?}", state.outcomes);
        assert!(state.maintenance.is_empty(), "{:?}", state.maintenance);
    }

    #[test]
    fn rit_a_sync_requested_after_a_windows_jobs_runs_before_them() {
        let root = indexed_repo("maintenance-priority-repo");
        let (kit, entered, release) = blocking_kit();
        let (service, recorded) = service_with("maintenance-priority", |options| options.kit_releases = kit);
        let key = root_key(&root);
        hold_root(&service.shared, &root, None);
        caught_up(&service.shared, &key, None);
        let shared = &service.shared;
        let (synced, later) = std::thread::scope(|scope| {
            let first = scope.spawn(|| run_maintenance(shared));
            entered.recv_timeout(LONG).expect("the first window reaches its Kit release step");
            let second = scope.spawn(|| run_maintenance(shared));
            assert!(wait_state(shared, |state| maintenance_waiting(state) == 5), "the second window's jobs wait");
            let sync = scope.spawn(|| sync_root(shared, &key, None));
            let sync_waits = |state: &ServiceState| state.queue.state().waiting.iter().any(|job| job.kind == JobKind::Sync);
            assert!(wait_state(shared, sync_waits), "the sync waits behind the window's jobs");
            release.send(()).unwrap();
            first.join().unwrap().unwrap();
            (sync.join().unwrap(), second.join().unwrap().unwrap())
        });
        let synced = synced.expect("the sync ran").expect("a held root's result");
        assert_eq!(synced.added.len() + synced.modified.len() + synced.removed.len(), 0);
        assert_eq!(later.steps.len(), 5);

        let tails: Vec<String> =
            recorded.jobs.all().iter().map(|line| line.split_once(' ').unwrap().1.to_string()).collect();
        let released = tails.iter().position(|tail| tail.starts_with("job end maintain-kit-release ")).unwrap();
        // A watch-sync of the fixture's own file events can queue at any time; the order under test is the sync's and
        // the window's, so watch-sync jobs are left out.
        let starts: Vec<&String> = tails[released + 1..]
            .iter()
            .filter(|tail| tail.starts_with("job start ") && !tail.starts_with("job start watch-sync "))
            .collect();
        assert_eq!(starts.first().map(|tail| tail.as_str()), Some(format!("job start sync {key}").as_str()), "{tails:?}");
        assert_eq!(starts.len(), 6, "then the second window's five jobs: {tails:?}");
    }

    #[test]
    fn an_enqueue_error_after_earlier_registrations_fails_the_window_and_leaves_nothing_kept() {
        let (service, recorded) = service("maintenance-enqueue-error");
        let shared = &service.shared;
        {
            let mut state = shared.lock();
            // The window's third job (pins, with no held root) is written and then its submit fails.
            state.queue.fail_submit_at = Some(state.queue.submits + 3);
        }

        let error = run_maintenance(shared).expect_err("a failed enqueue fails the window");

        assert!(error.message().starts_with("could not queue the maintenance window: "), "{error:?}");
        // The failed submit wrote the pins job but did not claim it; the runner's next lease or the next enqueue,
        // whichever comes first, claims it.
        let cleanup = shared.lock().queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, None, &[]).unwrap();
        shared.notify();
        let pins_ended = format!(" job end {} {MAINTENANCE_ROOT}", STEPS[3]);
        let settled = |state: &ServiceState| {
            let queue = state.queue.state();
            queue.running.is_none()
                && queue.waiting.is_empty()
                && recorded.jobs.all().iter().any(|line| line.contains(&pins_ended))
        };
        assert!(wait_state(shared, settled), "every job written, the unclaimed pins job included, runs");
        let lines = recorded.jobs.all();
        for step in [STEPS[0], STEPS[2], STEPS[3]] {
            let ended = format!(" job end {step} {MAINTENANCE_ROOT}");
            assert!(lines.iter().any(|line| line.contains(&ended)), "{step} ran: {lines:?}");
        }
        let cleanups = lines.iter().filter(|line| line.contains(&format!(" job end {} ", STEPS[0]))).count();
        assert_eq!(cleanups, 2, "the window's clean-up and the claiming enqueue's ({cleanup}) both ran: {lines:?}");
        let state = shared.lock();
        assert!(state.waiters.is_empty(), "{:?}", state.waiters);
        assert!(state.outcomes.is_empty(), "{:?}", state.outcomes);
        assert!(state.maintenance.is_empty(), "{:?}", state.maintenance);
    }

    #[test]
    fn an_earlier_failed_step_does_not_stop_the_later_steps_in_the_window_report() {
        let (service, _) = service_with("maintenance-failed-clean-up", |options| {
            options.kit_releases = Arc::new(|| Ok("kit fine".into()));
        });
        service.shared.lock().queue.clean_up_error = Some(BuilderQueueError::Kit("injected clean-up failure".into()));

        let report = run_maintenance(&service.shared).expect("a failed step is reported, not returned");

        assert_eq!(names(&report), STEPS);
        let failed = &report.steps[0].outcome;
        assert!(
            matches!(failed, StepOutcome::Failed(message) if message.contains("injected clean-up failure")),
            "{failed:?}"
        );
        assert_eq!(report.steps[1].outcome, StepOutcome::Done("no index is held by the builder".into()));
        assert_eq!(report.steps[2].outcome, StepOutcome::Done("tore down 0 gone roots, released 0 vanished held roots".into()));
        assert!(matches!(report.steps[3].outcome, StepOutcome::NotAvailable(_)), "{:?}", report.steps[3]);
        assert_eq!(report.steps[4].outcome, StepOutcome::Done("kit fine".into()));
    }
}
