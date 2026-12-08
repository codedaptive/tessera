use std::cell::Cell;

use super::engine_test_support::hand_store;
use super::job_mark::JobMark;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use ::store::{IndexCompletion, Store, StoreBatch, StoreError};

/// A store whose completion reads `before`.
fn seeded(name: &str, before: IndexCompletion) -> (TestDir, Store) {
    let (dir, store) = match before {
        IndexCompletion::Unrecorded => {
            let dir = temp_dir(name);
            let store = Store::open_writer(&dir.join("index.db")).unwrap();
            (dir, store)
        }
        _ => hand_store(name, &[], &[]),
    };
    if before == IndexCompletion::Incomplete {
        store.begin_index_job(1).unwrap();
    }
    (dir, store)
}

/// The `step_begin` hook a row hands the mark: none, one that succeeds, or one whose first call fails.
#[derive(Clone, Copy)]
enum Hook {
    None,
    Ok,
    FailsFirst,
}

#[test]
fn job_mark_sets_the_mark_once_for_a_sync_that_owns_its_job_and_writes_or_must_finish_the_index() {
    use IndexCompletion::{Complete, Incomplete, Unrecorded};
    // (row, completion before, job_step, hook, the `mark` calls' `writes`,
    //  set after open, the calls that err, set after the calls, hook calls after them,
    //  completion after them, completion after a finish and a call with a write)
    #[rustfmt::skip]
    let rows: [(&str, IndexCompletion, bool, Hook, &[bool], bool, usize, bool, usize, IndexCompletion, IndexCompletion); 11] = [
        ("complete, owned, a write follows: marked", Complete, false, Hook::None, &[true], false, 0, true, 0, Incomplete, Complete),
        ("complete, owned, nothing to write: no mark",
            Complete, false, Hook::None, &[false, false], false, 0, false, 0, Complete, Incomplete),
        ("complete, owned, called again after marking: still once",
            Complete, false, Hook::None, &[false, true, true], false, 0, true, 0, Incomplete, Complete),
        ("unrecorded, owned: marked at open with no row", Unrecorded, false, Hook::None, &[], true, 0, true, 0, Incomplete, Complete),
        ("incomplete, owned: marked at open with no row", Incomplete, false, Hook::None, &[false], true, 0, true, 0, Incomplete, Complete),
        ("complete, a step: never marked", Complete, true, Hook::None, &[true, true], false, 0, false, 0, Complete, Complete),
        ("unrecorded, a step: never marked", Unrecorded, true, Hook::None, &[true], false, 0, false, 0, Unrecorded, Complete),
        ("incomplete, a step: not marked by it", Incomplete, true, Hook::None, &[true], false, 0, false, 0, Incomplete, Complete),
        ("complete, a step with a hook, several writes: the hook once, in place of the store's mark",
            Complete, true, Hook::Ok, &[false, true, true, false, true], false, 0, true, 1, Complete, Complete),
        ("complete, a step with a hook, nothing to write: the hook never called",
            Complete, true, Hook::Ok, &[false, false], false, 0, false, 0, Complete, Complete),
        ("complete, a step whose hook fails first: the error returned, the next write tries again",
            Complete, true, Hook::FailsFirst, &[true, true, true], false, 1, true, 2, Complete, Complete),
    ];
    for (i, (row, before, job_step, hook, calls, opened, errs, set, hooked, marked, after)) in rows.into_iter().enumerate() {
        let name = format!("job-mark-{i}");
        let (_dir, store) = seeded(&name, before);
        assert_eq!(store.completion().unwrap(), before, "{row}: the seed");
        let count = Cell::new(0);
        let begin = || {
            count.set(count.get() + 1);
            match (hook, count.get()) {
                (Hook::FailsFirst, 1) => Err(StoreError::ReadOnly),
                _ => Ok(()),
            }
        };
        let step_begin: Option<&dyn Fn() -> Result<(), StoreError>> = match hook {
            Hook::None => None,
            Hook::Ok | Hook::FailsFirst => Some(&begin),
        };
        let mut mark = JobMark::open(&store, 5, job_step, step_begin).unwrap();
        assert_eq!(mark.is_set(), opened, "{row}: after open");
        assert_eq!(mark.resumes(), opened, "{row}: resumes exactly when open set the mark");
        let failed = calls.iter().filter(|writes| mark.mark(**writes).is_err()).count();
        assert_eq!(failed, errs, "{row}: the calls that returned an error");
        assert_eq!(mark.is_set(), set, "{row}: after the calls");
        assert_eq!(count.get(), hooked, "{row}: the hook's calls");
        assert_eq!(store.completion().unwrap(), marked, "{row}");
        store.finish_index_job(&StoreBatch::default(), &[], 6).unwrap();
        mark.mark(true).unwrap();
        assert_eq!(store.completion().unwrap(), after, "{row}: a mark set once is not set again");
    }
}
