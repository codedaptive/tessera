use super::InsertionMap;

// Fork frameworks/expo-router.ts:547,607 (a JavaScript `Map`): a copy keeps every entry in insertion order.
#[test]
fn zut_clone_keeps_entries_in_insertion_order() {
    let map = InsertionMap { entries: vec![("z".to_string(), 1), ("a".to_string(), 2)] };
    assert_eq!(map.clone().entries, [("z".to_string(), 1), ("a".to_string(), 2)]);
}
