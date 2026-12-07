//! `FailedParseCountAt for Store`: the files at the given paths that `Store::failed_parse_count` counts.

mod integration {
    use std::collections::BTreeMap;

    use ::shared::{ExtractionError, Severity};
    use persistence_kit::{Column, StoragePredicate, TypedValue};

    use super::super::failed_parse_count_at::FailedParseCountAt;
    use crate::database::test_store::{file, writer};
    use crate::{StoreBatch, StoreError};

    #[test]
    fn zit_store_failed_parse_count_at() {
        let (_dir, store) = writer("store-failed-parse-count-at");
        let error = |severity| ExtractionError {
            message: "parse".into(), file_path: None, line: None, column: None, severity, code: Some("parse_error".into()),
        };
        let mut failed = file("error.ts", "error");
        failed.errors = Some(vec![error(Severity::Warning)]);
        let mut warning = file("warning.ts", "warning");
        warning.errors = Some(vec![ExtractionError { code: Some("other".into()), ..error(Severity::Warning) }]);
        let mut corrupt = file("corrupt.ts", "corrupt");
        corrupt.node_count = 0;
        let files = [failed, warning, corrupt, file("notjson.ts", "notjson")];
        store.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        store.write_transaction(|rows| {
            for (path, errors) in [("corrupt.ts", r#"oops "severity":"error""#), ("notjson.ts", "not json")] {
                let predicate = StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text(path.into()));
                rows.update("files", BTreeMap::from([("errors".into(), TypedValue::Text(errors.into()))]), &predicate)
                    .map_err(StoreError::Kit)?;
            }
            Ok(())
        }).unwrap();
        // The corrupt row decodes as no errors and counts because it has no nodes.
        let cases: [(&[&str], usize); 3] = [
            (&[], 0),
            (&["warning.ts", "notjson.ts", "missing.ts"], 0),
            (&["error.ts", "corrupt.ts", "warning.ts"], 2),
        ];
        for (paths, expected) in cases {
            assert_eq!(store.failed_parse_count_at(paths).unwrap(), expected, "{paths:?}");
        }
    }
}
