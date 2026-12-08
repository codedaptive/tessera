use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

#[test]
fn a_table_opens_another_folder_only_once_given_an_opener_for_it() {
    let tmp = TempDir::new("proj-with-opener-in");
    let counts = Arc::new(Counts::default());
    let plain = OpenProjects::new(counting_opener(counts.clone()), None);
    assert!(plain.open_in(&tmp.path, Some(".codegraph-x")).is_err());
    let names = Arc::new(Mutex::new(Vec::new()));
    let table = plain.with_opener_in(counting_opener_in(counts.clone(), names.clone()));
    assert!(table.open_in(&tmp.path, Some(".codegraph-x")).is_ok());
    assert_eq!(*names.lock().unwrap(), [".codegraph-x"]);
}
