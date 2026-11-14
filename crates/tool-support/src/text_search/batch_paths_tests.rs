use super::batch_paths::batch_paths;

#[test]
fn packs_utf8_bytes_and_keeps_oversize_paths_in_their_own_batch() {
    let paths = vec![
        "a".to_string(),
        "é".to_string(),
        "longer".to_string(),
        "b".to_string(),
    ];
    assert_eq!(
        batch_paths(&paths, 5),
        vec![vec!["a", "é"], vec!["longer"], vec!["b"]]
    );
}

#[test]
fn empty_input_makes_no_batches() {
    assert!(batch_paths(&[], 0).is_empty());
}
