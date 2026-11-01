use super::pick_next::pick_next;
use super::queue_test_support::job;
use super::JobKind;

#[test]
fn a_sync_class_job_goes_before_an_earlier_cold_build() {
    let waiting = [job("x", JobKind::ColdBuild, "/x"), job("y", JobKind::ColdBuild, "/y"), job("z", JobKind::Sync, "/z")];
    assert_eq!(pick_next(&waiting, 0), Some(2));
}

#[test]
fn first_in_first_out_inside_each_class_and_every_sync_kind_is_sync_class() {
    let mut waiting = vec![job("c2", JobKind::ColdBuild, "/cold-2")];
    for (i, kind) in [JobKind::CatchUp, JobKind::WatchSync, JobKind::Seed, JobKind::Recover, JobKind::Sync, JobKind::Open]
        .into_iter()
        .enumerate()
    {
        waiting.push(job(&format!("s{i}"), kind, &format!("/s{i}")));
    }
    let mut order = Vec::new();
    while let Some(index) = pick_next(&waiting, 0) {
        order.push(waiting.remove(index).id);
    }
    assert_eq!(order, ["s0", "s1", "s2", "s3", "s4", "s5", "c2"]);
}

#[test]
fn a_retry_in_its_backoff_is_passed_over_until_it_is_due() {
    let mut retry = job("r", JobKind::CatchUp, "/r");
    retry.not_before_ms = 5_000;
    let waiting = [retry, job("c", JobKind::ColdBuild, "/c")];
    assert_eq!(pick_next(&waiting, 4_999), Some(1), "the cold build runs while the retry waits");
    assert_eq!(pick_next(&waiting, 5_000), Some(0), "due: the SYNC class goes first again");
    assert_eq!(pick_next(&waiting[..1], 4_999), None, "nothing ready");
    assert_eq!(pick_next(&[], 0), None);
}
