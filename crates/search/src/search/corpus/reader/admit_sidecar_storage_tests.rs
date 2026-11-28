use super::admit_sidecar_storage::admit_sidecar_storage;
use ::shared::test_support::TempDir;

mod integration {
    use super::*;

    #[test]
    fn zit_a_missing_path_is_none_and_no_file_is_created() {
        let dir = TempDir::new("admit-sidecar-missing");
        let path = dir.join("sidecar.db");

        assert!(matches!(admit_sidecar_storage(&path, 1.0), Ok(None)));
        assert!(!path.exists());
        assert!(!dir.join("sidecar.db-wal").exists());
        assert!(!dir.join("sidecar.db-shm").exists());
    }
}
