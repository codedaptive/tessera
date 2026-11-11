use std::collections::HashSet;

use super::{FenceKind, RebuildLease};

fn lease() -> RebuildLease {
    RebuildLease {
        key: "/project".into(),
        root: "/project".into(),
        kind: FenceKind::Index,
        serial: 1,
        ending: false,
        released: false,
        holds_writer: false,
        jobs: HashSet::new(),
    }
}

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
