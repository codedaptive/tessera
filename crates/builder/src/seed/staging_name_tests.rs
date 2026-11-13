use super::staging_name;

#[test]
fn staging_name_contains_the_pid_and_tag() {
    assert_eq!(staging_name(1234, "a0ef"), "tessera.db.seed-1234-a0ef.tmp");
    assert_eq!(staging_name(0, "0"), "tessera.db.seed-0-0.tmp");
}
