use super::queue_test_support::open_queue;
use super::{BuilderQueue, JobKind, QueuedJob};
use serde_json::json;

// Fork queue.ts:56-61, 99-109.
#[test]
fn fence_queue_canonicalizes_and_persists_also_roots() {
    let (dir, clock, mut queue) = open_queue("fence-also-roots");
    let alias = dir.join(".").to_string_lossy().into_owned();
    let canonical = std::fs::canonicalize(&*dir).unwrap().to_string_lossy().into_owned();
    let id = queue.enqueue_with_also_roots(JobKind::Seed, "/target", &[], &[alias]).unwrap();
    assert_eq!(queue.state().waiting[0].also_roots, vec![canonical.clone()]);
    drop(queue);
    let queue = BuilderQueue::open(&dir, clock).unwrap();
    assert_eq!(queue.state().waiting[0].id, id);
    assert_eq!(queue.state().waiting[0].also_roots, vec![canonical]);
}

// Fork queue.ts:56-61, 99-109; older payloads have no alsoRoots.
#[test]
fn fence_queue_reads_old_payload_and_omits_empty_also_roots() {
    let old = json!({"kind": "sync", "root": "/r", "paths": [], "attempt": 0, "not_before_ms": 0});
    let job: QueuedJob = serde_json::from_value(old).unwrap();
    assert!(job.also_roots.is_empty());
    assert!(serde_json::to_value(job).unwrap().get("also_roots").is_none());
}
