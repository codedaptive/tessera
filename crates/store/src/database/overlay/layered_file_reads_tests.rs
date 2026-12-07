mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::{Column, StoragePredicate, TypedValue};
    use shared::{EdgeKind, ExtractionError, Language, NodeKind, Severity};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{edge, file, node, writer};
    use crate::{FileReads, LayeredStore, Store, StoreBatch, StoreError};

    #[test]
    fn zit_merged_failed_parse_count_shadows_both_ways() {
        let (dir, base) = writer("merged-failed-parse-count");
        let error = ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None,
            severity: Severity::Error, code: None,
        };
        let mut e = file("e.ts", "base-e");
        e.errors = Some(vec![error.clone()]);
        let mut k = file("k.ts", "base-k");
        k.errors = Some(vec![error.clone()]);
        let mut t = file("t.ts", "base-t");
        t.errors = Some(vec![error.clone()]);
        base.write_batch(&StoreBatch { files: &[e, file("c.ts", "base-c"), k, t], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut c = file("c.ts", "overlay-c");
        c.errors = Some(vec![error]);
        layer.overlay.write_batch(&StoreBatch { files: &[file("e.ts", "overlay-e"), c], ..Default::default() }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let decoded = layer.all_files().unwrap().iter()
            .filter(|file| file.errors.as_ref().is_some_and(|errors| errors.iter().any(|error| error.severity == Severity::Error)))
            .count();
        let count = <LayeredStore as FileReads>::failed_parse_count(&layer).unwrap();
        assert_eq!(count, decoded);
        assert_eq!(count, 2);
        assert_eq!(Store::failed_parse_count(&layer.into_store()).unwrap(), 2);
    }

    #[test]
    fn zit_merged_failed_parse_count_drops_a_corrupt_shadowed_base_row() {
        let (dir, base) = writer("merged-failed-parse-corrupt-shadow");
        let error = ExtractionError {
            message: "parse error".into(), file_path: None, line: None, column: None,
            severity: Severity::Error, code: None,
        };
        let mut e = file("e.ts", "base-e");
        e.errors = Some(vec![error.clone()]);
        let mut k = file("k.ts", "base-k");
        k.errors = Some(vec![error.clone()]);
        let mut t = file("t.ts", "base-t");
        t.errors = Some(vec![error.clone()]);
        base.write_batch(&StoreBatch { files: &[e, file("c.ts", "base-c"), k, t], ..Default::default() }).unwrap();
        base.write_transaction(|rows| {
            let predicate = StoragePredicate::Eq(Column::new("files", "path"), TypedValue::Text("e.ts".into()));
            rows.update("files", BTreeMap::from([("errors".into(), TypedValue::Text(r#"oops "severity":"error""#.into()))]), &predicate)
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let mut c = file("c.ts", "overlay-c");
        c.errors = Some(vec![error]);
        layer.overlay.write_batch(&StoreBatch { files: &[file("e.ts", "overlay-e"), c], ..Default::default() }).unwrap();
        layer.overlay.write_transaction(|rows| {
            rows.insert("path_tombstones", BTreeMap::from([("path".into(), TypedValue::Text("t.ts".into()))]))
                .map_err(StoreError::Kit)?;
            Ok(())
        }).unwrap();
        assert_eq!(<LayeredStore as FileReads>::failed_parse_count(&layer).unwrap(), 2);
    }

    #[test]
    fn zit_merged_files_match_the_oracle_in_path_order() {
        let f = fixture("merged-files");
        assert_eq!(f.layer.all_files().unwrap(), f.oracle.all_files().unwrap());
        assert_eq!(f.layer.all_files().unwrap().iter().map(|v| v.path.as_str()).collect::<Vec<_>>(), ["a.ts", "b.ts"]);
    }

    #[test]
    fn zit_file_by_path_honors_replacement_and_tombstone() {
        let f = fixture("merged-file-path");
        for path in ["a.ts", "b.ts", "d.ts", "missing"] {
            assert_eq!(f.layer.file_by_path(path).unwrap(), f.oracle.file_by_path(path).unwrap());
        }
        assert_eq!(f.layer.file_by_path("a.ts").unwrap().unwrap().content_hash, "new");
        assert!(f.layer.file_by_path("d.ts").unwrap().is_none());
    }

    #[test]
    fn zit_merged_file_hashes_match_the_oracle() {
        let f = fixture("merged-file-hashes");
        assert_eq!(f.layer.file_hashes().unwrap(), f.oracle.file_hashes().unwrap());
    }

    #[test]
    fn zit_merged_cobol_lookup_matches_the_oracle() {
        let f = fixture("merged-cobol");
        let mut copybook = node("copy", "MEMBER.cpy", "copy/MEMBER.cpy", 1);
        copybook.kind = NodeKind::File;
        copybook.language = Language::Cobol;
        let nodes = [copybook];
        let batch = StoreBatch { nodes: &nodes, ..Default::default() };
        f.layer.overlay.write_batch(&batch).unwrap();
        f.oracle.write_batch(&batch).unwrap();
        let found = f.layer.cobol_files_by_stem("member").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found, f.oracle.cobol_files_by_stem("member").unwrap());
    }

    #[test]
    fn zit_merged_dominant_file_matches_the_oracle() {
        let f = fixture("merged-dominant");
        let edges: Vec<_> = (10..35).map(|line| edge("new-a", "new-a", EdgeKind::Calls, Some(line))).collect();
        let batch = StoreBatch { edges: &edges, ..Default::default() };
        f.layer.overlay.write_batch(&batch).unwrap();
        f.oracle.write_batch(&batch).unwrap();
        let dominant = f.layer.dominant_file().unwrap();
        assert!(dominant.is_some());
        assert_eq!(dominant, f.oracle.dominant_file().unwrap());
    }
}
