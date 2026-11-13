use super::is_dead_staging;

#[test]
fn only_another_dead_nonzero_staging_pid_is_dead() {
    let alive = |pid| pid == 42;
    assert!(is_dead_staging("tessera.db.seed-23-ab.tmp", 7, &alive));
    assert!(!is_dead_staging("tessera.db.seed-42-ab.tmp", 7, &alive));
    assert!(!is_dead_staging("tessera.db.seed-7-ab.tmp", 7, &alive));
    assert!(!is_dead_staging("tessera.db.seed-0-ab.tmp", 7, &alive));
    assert!(!is_dead_staging("unrelated-23-ab.tmp", 7, &alive));
    assert!(is_dead_staging("tessera.db.seed-23-ab.tmp-wal", 7, &alive));
}
