use super::engine_test_support::hand_store;
use super::job_mark::JobMark;
use ::repo_state::git::temp_dir;
use ::store::{IndexCompletion, Store, StoreBatch};

#[test]
fn job_mark_sets_the_mark_once_for_a_sync_that_owns_its_job_and_writes_or_must_finish_the_index() {
    use IndexCompletion::{Complete, Incomplete, Unrecorded};
    // (row, completion before, job_step, full_git, the `mark` calls' `writes`,
    //  set after open, set after the calls, completion after them, completion after a finish and a call with a write)
    #[rustfmt::skip]
    let rows: [(&str, IndexCompletion, bool, bool, &[bool], bool, bool, IndexCompletion, IndexCompletion); 9] = [
        ("complete, owned, a write follows: marked", Complete, false, false, &[true], false, true, Incomplete, Complete),
        ("complete, owned, nothing to write: no mark", Complete, false, false, &[false, false], false, false, Complete, Incomplete),
        ("complete, owned, called again after marking: still once",
            Complete, false, false, &[false, true, true], false, true, Incomplete, Complete),
        ("complete, owned, whole tree with git: marked at open with no row", Complete, false, true, &[], true, true, Incomplete, Complete),
        ("unrecorded, owned: marked at open with no row", Unrecorded, false, false, &[], true, true, Incomplete, Complete),
        ("incomplete, owned: marked at open with no row", Incomplete, false, false, &[false], true, true, Incomplete, Complete),
        ("complete, a step, whole tree with git: never marked", Complete, true, true, &[true, true], false, false, Complete, Complete),
        ("unrecorded, a step: never marked", Unrecorded, true, false, &[true], false, false, Unrecorded, Complete),
        ("incomplete, a step: not marked by it", Incomplete, true, false, &[true], false, false, Incomplete, Complete),
    ];
    for (i, (row, before, job_step, full_git, calls, opened, set, marked, after)) in rows.into_iter().enumerate() {
        let name = format!("job-mark-{i}");
        let (_dir, store) = match before {
            Unrecorded => {
                let dir = temp_dir(&name);
                let store = Store::open_writer(&dir.join("index.db")).unwrap();
                (dir, store)
            }
            _ => hand_store(&name, &[], &[]),
        };
        if before == Incomplete {
            store.begin_index_job(1).unwrap();
        }
        assert_eq!(store.completion().unwrap(), before, "{row}: the seed");
        let mut mark = JobMark::open(&store, 5, job_step, full_git).unwrap();
        assert_eq!(mark.is_set(), opened, "{row}: after open");
        for writes in calls {
            mark.mark(*writes).unwrap();
        }
        assert_eq!(mark.is_set(), set, "{row}: after the calls");
        assert_eq!(store.completion().unwrap(), marked, "{row}");
        store.finish_index_job(&StoreBatch::default(), &[], 6).unwrap();
        mark.mark(true).unwrap();
        assert_eq!(store.completion().unwrap(), after, "{row}: a mark set once is not set again");
    }
}
