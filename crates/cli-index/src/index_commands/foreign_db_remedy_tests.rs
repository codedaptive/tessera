mod integration {
    use super::super::foreign_db_remedy;
    use ::shared::test_support::TempDir;
    use ::shared::PROGRAM_NAME;

    #[test]
    fn zit_foreign_db_remedy_names_db_key_only_when_it_is_beside_the_file() {
        let with_key = TempDir::new("cli-index-foreign-db-remedy-key");
        std::fs::write(with_key.join("db.key"), b"").unwrap();
        let without_key = TempDir::new("cli-index-foreign-db-remedy-no-key");
        let rows = [
            ("db.key present", &with_key, format!(
                "It may be an encrypted index: restore the db.key it was made with in {} before moving or deleting that file, then run \"{PROGRAM_NAME} init\" again.",
                with_key.path.display())),
            ("db.key absent", &without_key, format!("Move or delete that file, then run \"{PROGRAM_NAME} init\" again.")),
        ];
        for (row, dir, expected) in rows {
            assert_eq!(foreign_db_remedy(&dir.path), expected, "{row}");
        }
    }
}
