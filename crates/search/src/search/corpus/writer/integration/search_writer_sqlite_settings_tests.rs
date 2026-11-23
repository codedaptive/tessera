use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use persistence_kit::SqliteTempStore;

/// Both writer connections use the sidecar SQLite settings. Reads configuration() because
/// pragma_i64 requires PersistenceKit's test-support feature.
#[test]
fn zit_writer_connections_use_sidecar_settings() {
    let dir = TempDir::new("writer-sqlite-settings");
    let mut writer = SearchWriter::open(&dir.join("tessera.db")).unwrap();
    let handles = writer.handles().unwrap();
    for (name, storage) in [
        ("sidecar", &handles.storage),
        ("delta", &handles.delta_storage),
    ] {
        assert_eq!(
            storage.configuration().sqlite_cache_size,
            Some(-64000),
            "{name} cache_size"
        );
        assert_eq!(
            storage.configuration().sqlite_temp_store,
            SqliteTempStore::Memory,
            "{name} temp_store"
        );
    }
}
