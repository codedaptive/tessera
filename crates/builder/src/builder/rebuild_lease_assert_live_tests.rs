use super::rebuild_lease_test_support::lease;

// Fork fences.ts:65-68.
#[test]
fn fence_lease_rejects_ending_or_released_independently() {
    let mut lease = lease();
    assert_eq!(lease.assert_live(), Ok(()));
    lease.ending = true;
    assert_eq!(lease.assert_live(), Err("the index lease for /project ended".into()));
    lease.ending = false;
    lease.released = true;
    assert_eq!(lease.assert_live(), Err("the index lease for /project ended".into()));
}
