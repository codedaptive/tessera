//! The adapter distinguishes schema, absent schema, NOTADB and inability to inspect.

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use crate::store::test_dir::TestDir;
use rusqlite::Connection;

#[test]
fn keeps_the_four_inspection_outcomes_distinct() {
    let root = TestDir::new("schema-probe-results");
    let path = root.join("fixture.db");
    assert_eq!(probe_schema(&path), SchemaProbeResult::Unknown);
    assert!(
        !path.exists(),
        "read-only probe must not create a missing file"
    );
    std::fs::write(&path, b"hello").unwrap();
    assert_eq!(probe_schema(&path), SchemaProbeResult::NotSqlite);
    std::fs::remove_file(&path).unwrap();
    let live = Connection::open(&path).unwrap();
    live.execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
        .unwrap();
    assert_eq!(probe_schema(&path), SchemaProbeResult::NoSchema);
    live.execute_batch("CREATE VIEW nodes AS SELECT 1").unwrap();
    assert_eq!(
        probe_schema(&path),
        SchemaProbeResult::NoSchema,
        "a view is not a nodes table"
    );
    live.execute_batch("DROP VIEW nodes; CREATE TABLE nodes(x)")
        .unwrap();
    assert_eq!(probe_schema(&path), SchemaProbeResult::Schema);
}
