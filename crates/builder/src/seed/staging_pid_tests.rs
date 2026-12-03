use super::staging_pid;

#[test]
fn staging_pid_accepts_only_the_contract_names() {
    let cases = [
        ("tessera.db.seed-123-a09f.tmp", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-journal", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-wal", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-shm", Some(123)),
        ("tessera.db.seed-123-A09F.tmp", None),
        ("tessera.db.seed-123-.tmp", None),
        ("codegraph.db.seed-123-a09f.tmp", None),
        ("tessera.db.seed-123-a09f.tmp-wal2", None),
        ("tessera.db.seed-4294967296-a.tmp", None),
        ("prefix-tessera.db.seed-123-a.tmp", None),
        ("tessera.db.seed--a.tmp", None),
        ("tessera.db.seed-0-0.tmp", Some(0)),
        ("tessera.db.seed-123-a09f.tmp-search.db", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-search-delta.db", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-search-base-7.db", Some(123)),
        ("tessera.db.seed-123-a09f.tmp-search.db-wal", None),
        ("tessera.db.seed-123-a09f.tmp-searchdb", None),
        ("tessera.db.seed-123-a09f.tmp-delta.db", None),
    ];
    for (name, expected) in cases {
        assert_eq!(staging_pid(name), expected, "{name}");
    }
}
