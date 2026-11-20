//! `park_reference_rows`: failed by row id under the tail; a reference without a row id is skipped; unique ids update
//! once per tail per `IN_CHUNK` ids, a repeated id updates each reference by id.

#[cfg(test)]
mod unit {
    use std::collections::BTreeMap;
    use std::sync::Mutex;

    use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
    use persistence_kit::TypedValue::{Int, Text};
    use persistence_kit::{
        Column, OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow,
        TypedValue,
    };

    use crate::database::query::text_in_chunks::IN_CHUNK;
    use crate::database::test_store::reference;
    use crate::database::writes::park_reference_rows::park_reference_rows;

    struct Update {
        table: String,
        values: BTreeMap<String, TypedValue>,
        predicate: StoragePredicate,
    }

    #[derive(Default)]
    struct RecordingRows(Mutex<Vec<Update>>);

    impl RowStore for RecordingRows {
        fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
            unreachable!()
        }

        fn upsert(
            &self,
            _: &str,
            _: BTreeMap<String, TypedValue>,
            _: &[String],
        ) -> StorageResult<RowHandle> {
            unreachable!()
        }

        fn update(
            &self,
            table: &str,
            values: BTreeMap<String, TypedValue>,
            predicate: &StoragePredicate,
        ) -> StorageResult<usize> {
            let count = match predicate {
                StoragePredicate::In(_, ids) => ids.len(),
                StoragePredicate::Eq(_, _) => 1,
                _ => panic!("unexpected predicate: {predicate:?}"),
            };
            self.0.lock().unwrap().push(Update {
                table: table.into(),
                values,
                predicate: predicate.clone(),
            });
            Ok(count)
        }

        fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
            unreachable!()
        }
        fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
            unreachable!()
        }
        fn query(
            &self,
            _: &str,
            _: Option<&StoragePredicate>,
            _: &[OrderClause],
            _: Option<usize>,
            _: Option<usize>,
        ) -> StorageResult<Vec<StorageRow>> {
            unreachable!()
        }
    }

    fn row(name: &str, id: Option<i64>) -> UnresolvedReference {
        let mut r = reference("source", name, "a.ts");
        r.row_id = id;
        r
    }

    fn module_row(id: i64) -> UnresolvedReference {
        let mut r = row("lazy-import:./x/Bar", Some(id));
        r.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        r
    }

    fn assert_update(
        update: &Update,
        tail: &str,
        module: i64,
        expected_ids: &[TypedValue],
        grouped: bool,
    ) {
        assert_eq!(update.table, "unresolved_refs");
        assert_eq!(
            update.values,
            BTreeMap::from([
                ("status".to_string(), Text("failed".into())),
                ("name_tail".to_string(), Text(tail.into())),
                ("module_parked".to_string(), Int(module)),
            ])
        );
        match (&update.predicate, grouped) {
            (StoragePredicate::In(column, ids), true) => {
                assert_eq!(column, &Column::new("unresolved_refs", "id"));
                assert_eq!(ids, expected_ids);
            }
            (StoragePredicate::Eq(column, id), false) => {
                assert_eq!(column, &Column::new("unresolved_refs", "id"));
                assert_eq!(std::slice::from_ref(id), expected_ids);
            }
            (predicate, _) => panic!("unexpected predicate: {predicate:?}"),
        }
    }

    #[test]
    fn zut_unique_ids_park_one_update_per_tail() {
        let rows = RecordingRows::default();
        let refs = [
            row("a.foo", Some(11)),
            module_row(12),
            row("b.foo", Some(13)),
            row("baz", Some(14)),
            module_row(15),
            row("c.foo", Some(16)),
        ];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 6);
        let calls = rows.0.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(11), Int(13), Int(16)], true);
        assert_update(&calls[1], "module:Bar", 1, &[Int(12), Int(15)], true);
        assert_update(&calls[2], "baz", 0, &[Int(14)], true);
    }

    #[test]
    fn zut_reference_without_row_id_is_skipped_in_groups() {
        let rows = RecordingRows::default();
        let refs = [
            row("ignored.foo", None),
            row("a.foo", Some(21)),
            row("ignored.baz", None),
            row("b.foo", Some(22)),
        ];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 2);
        let calls = rows.0.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_update(&calls[0], "foo", 0, &[Int(21), Int(22)], true);
    }

    #[test]
    fn zut_repeated_row_id_keeps_per_reference_updates() {
        let rows = RecordingRows::default();
        let refs = [row("a.foo", Some(31)), row("baz", Some(32)), module_row(31)];
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), 3);
        let calls = rows.0.lock().unwrap();
        assert_eq!(calls.len(), 3);
        assert_update(&calls[0], "foo", 0, &[Int(31)], false);
        assert_update(&calls[1], "baz", 0, &[Int(32)], false);
        assert_update(&calls[2], "module:Bar", 1, &[Int(31)], false);
    }

    #[test]
    fn zut_group_larger_than_in_chunk_splits() {
        let rows = RecordingRows::default();
        let refs: Vec<_> = (0..=IN_CHUNK)
            .map(|id| row("a.foo", Some(i64::try_from(id).unwrap())))
            .collect();
        assert_eq!(park_reference_rows(&rows, &refs).unwrap(), IN_CHUNK + 1);
        let calls = rows.0.lock().unwrap();
        assert_eq!(calls.len(), 2);
        let ids: Vec<_> = (0..IN_CHUNK)
            .map(|id| Int(i64::try_from(id).unwrap()))
            .collect();
        assert_update(&calls[0], "foo", 0, &ids, true);
        assert_update(
            &calls[1],
            "foo",
            0,
            &[Int(i64::try_from(IN_CHUNK).unwrap())],
            true,
        );
    }
}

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
        let refs = [
            module,
            reference("a", "util.greet", "a.ts"),
            reference("a", "untouched", "a.ts"),
        ];
        store
            .write_batch(&StoreBatch {
                references: &refs,
                ..StoreBatch::default()
            })
            .unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        let mut failed = pending[..2].to_vec();
        failed.push(reference("a", "untouched", "a.ts"));
        assert_eq!(
            store
                .write_transaction(|rows| park_reference_rows(rows, &failed))
                .unwrap(),
            2
        );
        let remaining = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].reference_name, "untouched");
        let rows = store
            .rows()
            .query_projected(
                "unresolved_refs",
                &["reference_name", "status", "name_tail", "module_parked"],
                None,
                &[],
                None,
                None,
            )
            .unwrap();
        let module = rows
            .iter()
            .find(|r| r.get("reference_name") == Some(&Text("lazy-import:./pages/Team".into())))
            .unwrap();
        assert_eq!(module.get("status"), Some(&Text("failed".into())));
        assert_eq!(module.get("name_tail"), Some(&Text("module:Team".into())));
        assert_eq!(module.get("module_parked"), Some(&Int(1)));
        let plain = rows
            .iter()
            .find(|r| r.get("reference_name") == Some(&Text("util.greet".into())))
            .unwrap();
        assert_eq!(plain.get("status"), Some(&Text("failed".into())));
        assert_eq!(plain.get("name_tail"), Some(&Text("greet".into())));
        assert_eq!(plain.get("module_parked"), Some(&Int(0)));
    }
}
