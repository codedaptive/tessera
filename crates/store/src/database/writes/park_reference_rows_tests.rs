//! `park_reference_rows`: failed by row id under the tail; a reference without a row id is skipped.

mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use persistence_kit::TypedValue::{Int, Text};

    use crate::database::test_store::{reference, writer};
    use crate::database::writes::park_reference_rows::park_reference_rows;
    use crate::database::StoreBatch;

    #[test]
    fn zit_resolve_batch_park_rows_marks_tails_and_skips_missing_row_id() {
        let (_dir, store) = writer("resolve-park-helper");
        let mut module = reference("a", "lazy-import:./pages/Team", "a.ts");
        module.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        let refs = [module, reference("a", "util.greet", "a.ts"), reference("a", "untouched", "a.ts")];
        store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        let mut failed = pending[..2].to_vec();
        failed.push(reference("a", "untouched", "a.ts"));
        assert_eq!(store.write_transaction(|rows| park_reference_rows(rows, &failed)).unwrap(), 2);
        let remaining = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].reference_name, "untouched");
        let rows = store.rows().query_projected("unresolved_refs", &["reference_name", "status", "name_tail", "module_parked"], None, &[], None, None).unwrap();
        let module = rows.iter().find(|r| r.get("reference_name") == Some(&Text("lazy-import:./pages/Team".into()))).unwrap();
        assert_eq!(module.get("status"), Some(&Text("failed".into())));
        assert_eq!(module.get("name_tail"), Some(&Text("module:Team".into())));
        assert_eq!(module.get("module_parked"), Some(&Int(1)));
        let plain = rows.iter().find(|r| r.get("reference_name") == Some(&Text("util.greet".into()))).unwrap();
        assert_eq!(plain.get("status"), Some(&Text("failed".into())));
        assert_eq!(plain.get("name_tail"), Some(&Text("greet".into())));
        assert_eq!(plain.get("module_parked"), Some(&Int(0)));
    }
}
