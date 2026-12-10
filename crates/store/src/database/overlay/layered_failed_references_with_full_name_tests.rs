use super::layered_failed_references_named_tests::fixture;

mod integration {
    use super::*;

    #[test]
    fn zit_full_name_handle_reads_merged_failed_references() {
        let f = fixture("full-name-merged");
        let handle = f.layer.into_store();
        for (name, expected_ids) in [
            ("pkg.new", vec![handle.failed_references_named(&["new"]).unwrap()[0].0.row_id]),
            ("pkg.replace", vec![handle.failed_references_named(&["replace"]).unwrap()[0].0.row_id]),
            ("pkg.hidden", vec![]),
            ("pkg.tomb", vec![]),
            ("pkg.keep", vec![Some(f.base_id)]),
        ] {
            let ids: Vec<_> = handle.failed_references_with_full_name(&[name]).unwrap()
                .into_iter().map(|(reference, _)| reference.row_id).collect();
            assert_eq!(ids, expected_ids, "{name}");
        }

        let names = ["pkg.replace", "pkg.orphan", "pkg.hidden", "pkg.tomb", "pkg.pending", "pkg.new", "pkg.keep", "pkg.copied"];
        let without_ids = |mut rows: Vec<(shared::UnresolvedReference, shared::Node)>| {
            for (reference, _) in &mut rows { reference.row_id = None; }
            rows
        };
        assert_eq!(
            without_ids(handle.failed_references_with_full_name(&names).unwrap()),
            without_ids(f.oracle.failed_references_with_full_name(&names).unwrap()),
        );
    }
}
