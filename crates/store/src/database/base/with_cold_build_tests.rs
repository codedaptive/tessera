//! Cold builds bracket writer commits with bulk WAL settings and a final checkpoint.

mod integration {
    use std::cell::Cell;

    use crate::database::test_store;
    use crate::database::{Store, StoreError};

    fn write_many_commits(store: &Store) -> Result<(), StoreError> {
        let a = "a".repeat(131_072);
        let b = "b".repeat(131_072);
        for i in 0..100 {
            store.set_metadata("cold-build-payload", if i % 2 == 0 { &a } else { &b }, i)?;
        }
        Ok(())
    }

    #[test]
    fn zit_cold_build_keeps_wal_growing_then_truncates_on_success() {
        let (_dir, store) = test_store::writer("cold-build-success");
        let value = store
            .with_cold_build(|store| {
                write_many_commits(store)?;
                assert!(store.wal_size_bytes() > 8_192_000);
                Ok(73)
            })
            .unwrap();
        assert_eq!(value, 73);
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
        write_many_commits(&store).unwrap();
        assert!(store.wal_size_bytes() > 0);
        assert!(store.wal_size_bytes() < 4_505_600);
    }

    #[test]
    fn zit_cold_build_preserves_error_truncates_and_restores_auto_checkpoint() {
        let (_dir, store) = test_store::writer("cold-build-error");
        let result: Result<(), StoreError> = store.with_cold_build(|store| {
            write_many_commits(store)?;
            assert!(store.wal_size_bytes() > 8_192_000);
            Err(StoreError::SchemaVersion {
                found: 17,
                expected: 29,
            })
        });
        assert!(matches!(
            result,
            Err(StoreError::SchemaVersion {
                found: 17,
                expected: 29
            })
        ));
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
        write_many_commits(&store).unwrap();
        assert!(store.wal_size_bytes() > 0);
        assert!(store.wal_size_bytes() < 4_505_600);
    }

    #[test]
    fn zit_cold_build_closes_bracket_before_resuming_a_panic() {
        let (_dir, store) = test_store::writer("cold-build-panic");
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            store.with_cold_build(|s| -> Result<(), StoreError> {
                write_many_commits(s).unwrap();
                panic!("cold build panic")
            })
        }));
        let panic = result.unwrap_err();
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"cold build panic"));
        assert_eq!(store.wal_size_bytes(), 0);
        assert_eq!(store.storage().wal_autocheckpoint_pages().unwrap(), 1000);
    }

    #[test]
    fn zit_cold_build_refuses_reader_without_calling_build() {
        let (dir, _writer) = test_store::writer("cold-build-reader");
        let reader = Store::open_reader(&dir.join(".codegraph/tessera.db")).unwrap();
        let called = Cell::new(false);
        let result = reader.with_cold_build(|_| {
            called.set(true);
            Ok(())
        });
        assert!(matches!(result, Err(StoreError::ReadOnly)));
        assert!(!called.get());
    }
}
