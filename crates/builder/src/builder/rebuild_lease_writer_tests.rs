use super::rebuild_lease_test_support::lease;

// Fork fences.ts:75-77: no lease job has taken writer.pid for a fresh lease.
#[test]
fn fence_lease_writer_is_false_for_a_fresh_lease() {
    assert!(!lease().writer());
}
