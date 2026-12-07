//! `FailedParseCountAt for LayeredStore`: a shadowed path answers from the overlay, any other from the base.

mod integration {
    use std::collections::BTreeMap;

    use ::shared::{ExtractionError, FileRecord, Severity};
    use persistence_kit::TypedValue;

    use super::super::failed_parse_count_at::FailedParseCountAt;
    use crate::database::test_store::{file, writer};
    use crate::{FileReads, LayeredStore, StoreBatch, StoreError};

    fn failed(path: &str, hash: &str) -> FileRecord {
        let error = ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None, severity: Severity::Warning, code: Some("parse_error".into()),
        };
        FileRecord { errors: Some(vec![error]), ..file(path, hash) }
    }

    /// Base: errors at a.ts, b.ts, k.ts and z.ts. The middle rewrites a.ts clean, tombstones b.ts and adds an error
    /// at m.ts; the top layer is empty.
    #[test]
    fn zit_layered_store_failed_parse_count_at() {
        let (dir, base) = writer("layered-failed-parse-count-at");
        let base_files = [failed("a.ts", "a"), failed("b.ts", "b"), failed("k.ts", "k"), failed("z.ts", "z")];
        base.write_batch(&StoreBatch { files: &base_files, ..Default::default() }).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        let middle_files = [file("a.ts", "a2"), failed("m.ts", "m")];
        middle.overlay.write_batch(&StoreBatch { files: &middle_files, ..Default::default() }).unwrap();
        middle.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("b.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        // (paths, count)
        let cases: [(&[&str], usize); 4] = [
            (&["a.ts"], 0),
            (&["b.ts"], 0),
            (&["m.ts"], 1),
            (&["a.ts", "b.ts", "k.ts", "m.ts", "missing.ts"], 2),
        ];
        for (paths, expected) in cases {
            assert_eq!(top.failed_parse_count_at(paths).unwrap(), expected, "{paths:?}");
        }
        assert_eq!(<LayeredStore as FileReads>::failed_parse_count(&top).unwrap(), 3);
    }
}
