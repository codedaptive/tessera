use super::fresh_checkpoint::fresh_checkpoint;
use repo_state::{fake_vcs::FakeVcs, Revision};
use server_core::protocol::{FreshSync, FreshSyncError};
use std::cell::Cell;
use std::collections::VecDeque;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use tool_support::checkpoint::{AnswerCheckpoint, Dirty};

/// Answers each `sync_within` with the next scripted outcome and records the time it was passed.
struct ScriptedSync {
    answers: Mutex<VecDeque<Result<usize, FreshSyncError>>>,
    passed: Mutex<Vec<Duration>>,
}

impl FreshSync for ScriptedSync {
    fn sync_now(&self, _: &Path) -> Result<usize, FreshSyncError> {
        unreachable!("the wait syncs through sync_within")
    }

    fn sync_within(&self, root: &Path, within: Duration) -> Result<usize, FreshSyncError> {
        assert_eq!(root, Path::new("/project"));
        self.passed.lock().unwrap().push(within);
        self.answers.lock().unwrap().pop_front().expect("unexpected sync")
    }
}

fn checkpoint(pending: Option<usize>, waited_ms: u64, timed_out: bool) -> AnswerCheckpoint {
    let fresh = pending == Some(0);
    AnswerCheckpoint { head: Some("abc123".into()), dirty: Dirty::None, pending, fresh, waited_ms, timed_out, sync_error: None }
}

/// Runs the wait from clock 100 with a 1000 ms bound unless `timeout` says otherwise: its result, the times each
/// sync was passed, and the sleeps.
fn run(
    measures: &[Option<usize>],
    answers: Vec<Result<usize, FreshSyncError>>,
    timeout: u64,
) -> (Result<AnswerCheckpoint, String>, Vec<Duration>, Vec<u64>) {
    let vcs = FakeVcs { revision: Box::new(|_| Ok(Revision("abc123".into()))), dirty_paths: Box::new(|_| Ok(vec![])), ..FakeVcs::default() };
    let sync = ScriptedSync { answers: Mutex::new(answers.into()), passed: Mutex::new(Vec::new()) };
    let mut measures: VecDeque<_> = measures.iter().copied().collect();
    let clock = Cell::new(100);
    let mut sleeps = Vec::new();
    let result = fresh_checkpoint(
        Path::new("/project"),
        &vcs,
        &mut || measures.pop_front().expect("unexpected measure"),
        &sync,
        timeout,
        &|| clock.get(),
        &mut |ms| {
            sleeps.push(ms);
            clock.set(clock.get() + ms);
        },
    );
    assert!(measures.is_empty(), "unconsumed measurements");
    assert!(sync.answers.lock().unwrap().is_empty(), "unconsumed syncs");
    let passed = sync.passed.lock().unwrap().clone();
    (result, passed, sleeps)
}

#[test]
fn zut_fresh_checkpoint_waits_syncs_and_reports() {
    let ms = Duration::from_millis;
    let contended = || Err(FreshSyncError::LockContended("held".into()));
    let rows: Vec<(&str, Vec<Option<usize>>, Vec<Result<usize, FreshSyncError>>, u64, Result<AnswerCheckpoint, String>, Vec<Duration>, Vec<u64>)> = vec![
        ("fresh at once", vec![Some(0)], vec![], 1000, Ok(checkpoint(Some(0), 0, false)), vec![], vec![]),
        ("one sync", vec![Some(2), Some(0)], vec![Ok(2)], 1000, Ok(checkpoint(Some(0), 0, false)), vec![ms(1000)], vec![]),
        ("contention retries after a poll", vec![Some(2), Some(2), Some(2), Some(0)], vec![contended(), contended(), Ok(2)], 1000,
            Ok(checkpoint(Some(0), 500, false)), vec![ms(1000), ms(750), ms(500)], vec![250, 250]),
        ("contention to the bound", vec![Some(1), Some(1), Some(1)], vec![contended(), contended()], 300,
            Ok(checkpoint(Some(1), 300, true)), vec![ms(300), ms(50)], vec![250, 50]),
        ("a failed sync is an error", vec![Some(2), Some(1)], vec![Err(FreshSyncError::Failed("boom".into()))], 1000,
            Err("boom".into()), vec![ms(1000)], vec![]),
        ("no builder with files pending is an error", vec![Some(2), Some(2)], vec![Err(FreshSyncError::NoBuilder)], 1000,
            Err("this session holds the index read-only".into()), vec![ms(1000)], vec![]),
    ];
    for (name, measures, answers, timeout, expected, passed, sleeps) in rows {
        assert_eq!(run(&measures, answers, timeout), (expected, passed, sleeps), "{name}");
    }
}
