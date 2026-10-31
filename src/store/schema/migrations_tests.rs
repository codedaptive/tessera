//! `MIGRATIONS`: the fork's migrations, in order. Each `migration_versions/v*_tests.rs` checks one migration's SQL
//! and description against the fork's source.

use super::{MigrationStep, MIGRATIONS, SCHEMA_VERSION};
use crate::store::reference_tail::{MEMBER_TAIL_SQL, MODULE_PARKED_SQL};

#[test]
fn the_versions_run_from_two_to_the_schema_version_in_order() {
    let versions: Vec<u32> = MIGRATIONS.iter().map(|m| m.version).collect();
    assert_eq!(versions, (2..=SCHEMA_VERSION).collect::<Vec<_>>());
    // The fork's pr19-improvements test: the constant tracks the highest migration.
    assert_eq!(MIGRATIONS.last().map(|m| m.version), Some(SCHEMA_VERSION));
}

#[test]
fn the_v16_index_spells_the_member_tail_expression() {
    let MigrationStep::Sql(sql) = MIGRATIONS[MIGRATIONS.len() - 1].steps[0] else {
        panic!("v16 is one SQL step");
    };
    assert!(sql.contains(&format!(
        "ON unresolved_refs(status, {MEMBER_TAIL_SQL}) WHERE {MODULE_PARKED_SQL};"
    )));
}

#[test]
fn the_v10_and_v11_synthesis_index_tolerates_malformed_json() {
    // The fork's migrations-synthesis-json test: both definitions guard json_extract with json_valid.
    for version in [10, 11] {
        let migration = MIGRATIONS
            .iter()
            .find(|m| m.version == version)
            .expect("present");
        let MigrationStep::Sql(sql) = migration.steps[0] else {
            panic!("one SQL step")
        };
        assert!(sql.contains(
            "CASE WHEN json_valid(metadata) THEN json_extract(metadata, '$.registeredAt') END"
        ));
    }
}
