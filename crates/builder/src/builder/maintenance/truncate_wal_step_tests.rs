use super::truncate_wal_step::truncate_wal_step;
use super::StepOutcome;

#[test]
fn truncate_is_not_available_until_the_store_seam_lands() {
    match truncate_wal_step("/x/r") {
        StepOutcome::NotAvailable(reason) => {
            assert!(reason.contains("Store::truncate_wal"), "{reason}");
            assert!(reason.contains("never PersistenceKit directly"), "{reason}");
        }
        other => panic!("expected NotAvailable, got {other:?}"),
    }
}
