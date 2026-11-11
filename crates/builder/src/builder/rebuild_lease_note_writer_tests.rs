use super::rebuild_lease_test_support::lease;

// Fork fences.ts:70-76.
#[test]
fn fence_lease_records_writer_ownership() {
    let mut lease = lease();
    assert!(!lease.writer());
    lease.note_writer();
    assert!(lease.writer());
    lease.note_writer();
    assert!(lease.writer());
}
