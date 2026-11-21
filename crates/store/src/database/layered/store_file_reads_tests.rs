mod integration {
    use ::shared::{EdgeKind, Language, NodeKind};
    use crate::database::test_store::{edge, file, node, seeded, writer};
    use crate::{DominantFileResult, FileReads, Store, StoreBatch};

    #[test]
    fn zit_all_files_returns_the_indexed_paths() {
        let (_dir, store) = seeded("layer-all-files");
        let mut paths: Vec<_> = <Store as FileReads>::all_files(&store).unwrap().into_iter().map(|file| file.path).collect();
        paths.sort();
        assert_eq!(paths, ["a.ts", "b.ts"]);
        let (_empty_dir, empty) = writer("layer-all-files-empty");
        assert!(<Store as FileReads>::all_files(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_file_by_path_returns_the_record_or_none() {
        let (_dir, store) = seeded("layer-file-path");
        let found = <Store as FileReads>::file_by_path(&store, "a.ts").unwrap().unwrap();
        assert_eq!((found.path.as_str(), found.content_hash.as_str()), ("a.ts", "ha"));
        assert!(<Store as FileReads>::file_by_path(&store, "missing").unwrap().is_none());
    }

    #[test]
    fn zit_file_hashes_returns_paths_and_hashes() {
        let (_dir, store) = seeded("layer-file-hashes");
        let mut hashes = <Store as FileReads>::file_hashes(&store).unwrap();
        hashes.sort();
        assert_eq!(hashes, [("a.ts".into(), "ha".into()), ("b.ts".into(), "hb".into())]);
        let (_empty_dir, empty) = writer("layer-file-hashes-empty");
        assert!(<Store as FileReads>::file_hashes(&empty).unwrap().is_empty());
    }

    #[test]
    fn zit_cobol_files_by_stem_finds_copybooks() {
        let (_dir, store) = writer("layer-cobol");
        let mut copybook = node("copy", "MEMBER.cpy", "copy/MEMBER.cpy", 1);
        copybook.kind = NodeKind::File;
        copybook.language = Language::Cobol;
        store.write_batch(&StoreBatch { nodes: &[copybook], ..Default::default() }).unwrap();
        let found = <Store as FileReads>::cobol_files_by_stem(&store, "member").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "copy");
        assert!(<Store as FileReads>::cobol_files_by_stem(&store, "other").unwrap().is_empty());
    }

    #[test]
    fn zit_dominant_file_returns_the_useful_file_or_none() {
        let (_dir, store) = writer("layer-dominant");
        assert_eq!(<Store as FileReads>::dominant_file(&store).unwrap(), None);
        let nodes = [node("s", "source", "core.ts", 1), node("t", "target", "core.ts", 2)];
        let edges: Vec<_> = (1..=25).map(|line| edge("s", "t", EdgeKind::Calls, Some(line))).collect();
        store.write_batch(&StoreBatch { nodes: &nodes, edges: &edges, files: &[file("core.ts", "h")], ..Default::default() }).unwrap();
        assert_eq!(<Store as FileReads>::dominant_file(&store).unwrap(), Some(DominantFileResult { file_path: "core.ts".into(), edge_count: 25, next_edge_count: 0 }));
    }
}
