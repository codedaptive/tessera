use std::collections::BTreeMap;
use std::sync::Mutex;

use persistence_kit::{
    OrderClause, RowHandle, RowKey, RowStore, StorageError, StoragePredicate, StorageResult, StorageRow, TypedValue,
};

use ::shared::Node;
use crate::database::base::store_error::StoreError;
use crate::database::test_store::node;

use super::write_search_counts::write_search_counts;

/// Rows that only record each insert, as `lengths <node_id> <file_path> <length>` or
/// `terms <term> <file_path> <node_id>`, and fail the insert numbered `fail_at` (0-based) without recording it.
struct Recording {
    inserts: Mutex<Vec<String>>,
    fail_at: Option<usize>,
}

fn recording(fail_at: Option<usize>) -> Recording {
    Recording { inserts: Mutex::new(Vec::new()), fail_at }
}

fn failure() -> StorageError {
    StorageError::ConstraintViolation { detail: "full".into() }
}

fn value(values: &BTreeMap<String, TypedValue>, column: &str) -> String {
    match values.get(column) {
        Some(TypedValue::Text(text)) => text.clone(),
        Some(TypedValue::Int(number)) => number.to_string(),
        other => panic!("{column}: {other:?}"),
    }
}

impl RowStore for Recording {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        let mut inserts = self.inserts.lock().unwrap();
        if self.fail_at == Some(inserts.len()) {
            return Err(failure());
        }
        let columns: &[&str] = match table {
            "search_lengths" => &["node_id", "file_path", "length"],
            "search_terms" => &["term", "file_path", "node_id"],
            other => panic!("insert into {other}"),
        };
        let shown: Vec<String> = columns.iter().map(|column| value(&values, column)).collect();
        let name = table.trim_start_matches("search_");
        inserts.push(format!("{name} {}", shown.join(" ")));
        Ok(RowHandle::new(table, RowKey::nil()))
    }

    fn upsert(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> {
        panic!("upsert")
    }

    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> {
        panic!("update")
    }

    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> {
        panic!("delete")
    }

    fn query(
        &self,
        _: &str,
        _: Option<&StoragePredicate>,
        _: &[OrderClause],
        _: Option<usize>,
        _: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        panic!("query")
    }

    fn count(&self, _: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> {
        panic!("count")
    }
}

/// A node `id` named `name` in `file`, its qualified name `name` and no docstring or signature: its tokens are the
/// id and the name twice.
fn named(id: &str, name: &str, file: &str) -> Node {
    let mut item = node(id, name, file, 1);
    item.qualified_name = name.into();
    item
}

#[test]
fn writes_the_length_with_repeats_and_each_distinct_term_once() {
    let rows = recording(None);
    let mut item = named("n", "Beta", "dir/b.ts");
    item.signature = Some("beta(Gamma)".into());
    write_search_counts(&rows, &[&item]).unwrap();
    // n, beta, beta, beta, gamma: five tokens, three distinct.
    assert_eq!(
        *rows.inserts.lock().unwrap(),
        [
            "lengths n dir/b.ts 5",
            "terms beta dir/b.ts n",
            "terms gamma dir/b.ts n",
            "terms n dir/b.ts n",
        ]
    );
}

#[test]
fn writes_lengths_in_node_order_then_all_terms_by_term_file_and_node() {
    let rows = recording(None);
    let nodes = [named("q2", "Pear", "b.rs"), named("q1", "pear", "b.rs"), named("k", "PEAR", "a.rs")];
    write_search_counts(&rows, &nodes.iter().collect::<Vec<_>>()).unwrap();
    assert_eq!(
        *rows.inserts.lock().unwrap(),
        [
            "lengths q2 b.rs 3",
            "lengths q1 b.rs 3",
            "lengths k a.rs 3",
            "terms k a.rs k",
            "terms pear a.rs k",
            "terms pear b.rs q1",
            "terms pear b.rs q2",
            "terms q1 b.rs q1",
            "terms q2 b.rs q2",
        ]
    );
}

#[test]
fn no_nodes_write_nothing() {
    let rows = recording(None);
    write_search_counts(&rows, &[]).unwrap();
    assert!(rows.inserts.lock().unwrap().is_empty());
}

#[test]
fn the_first_failing_insert_stops_the_write_with_its_error() {
    // Inserts 0 and 1 are the two lengths, 2 is the first term; 3 fails.
    let rows = recording(Some(3));
    let nodes = [named("b", "zed", "x.rs"), named("a", "yak", "x.rs")];
    let result = write_search_counts(&rows, &nodes.iter().collect::<Vec<_>>());
    assert!(matches!(result, Err(StoreError::Kit(error)) if error == failure()));
    assert_eq!(*rows.inserts.lock().unwrap(), ["lengths b x.rs 3", "lengths a x.rs 3", "terms a x.rs a"]);
}
