use super::super::open_writer_handles::open_writer_handles;
use ::shared::test_support::TempDir;

#[test]
fn the_first_call_creates_the_delta_and_later_calls_keep_it() {
    let dir = TempDir::new("writer-handles-open-delta");
    let sidecar = dir.join("tessera-search.db");
    let delta_file = dir.join("tessera-search-delta.db");
    let mut handles = open_writer_handles(&sidecar).unwrap();
    assert!(!delta_file.exists(), "no delta before the first call");
    let first = handles.open_delta(&sidecar).unwrap() as *const _;
    assert!(delta_file.is_file(), "created by the first call");
    assert_eq!(
        handles.open_delta(&sidecar).unwrap() as *const _,
        first,
        "kept"
    );
}
