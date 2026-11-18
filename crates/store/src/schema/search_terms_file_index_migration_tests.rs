use persistence_kit::SchemaOperation;

use super::search_terms_file_index_migration::search_terms_file_index_migration;

#[test]
fn zut_search_terms_file_index_migration_drops_only_file_index_from_v5_to_v6() {
    let migration = search_terms_file_index_migration();
    assert_eq!((migration.from_version, migration.to_version), (5, 6));
    let [SchemaOperation::DropIndex { name }] = migration.operations.as_slice() else {
        panic!("expected exactly one DropIndex operation");
    };
    assert_eq!(name, "idx_search_terms_file");
    assert_eq!(super::STORE_SCHEMA_VERSION, 6);
    let schema = super::store_schema();
    let last = schema.migrations.last().unwrap();
    assert_eq!((last.from_version, last.to_version), (5, 6));
    let [SchemaOperation::DropIndex { name }] = last.operations.as_slice() else {
        panic!("expected the last migration to drop exactly one index");
    };
    assert_eq!(name, "idx_search_terms_file");
}
