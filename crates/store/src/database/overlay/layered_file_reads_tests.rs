mod integration {
    use shared::{EdgeKind, Language, NodeKind};
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::{edge, node};
    use crate::{FileReads, StoreBatch};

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
