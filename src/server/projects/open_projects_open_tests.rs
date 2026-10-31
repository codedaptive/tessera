use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use crate::shared::test_repo::TempDir;
use std::sync::Arc;

#[test]
fn opens_a_root_once_and_keeps_the_tables_last_use_order() {
    let tmp = TempDir::new("proj-open");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), None);
    let first = table.open(&a).unwrap();
    table.open(&b).unwrap();
    // Another spelling of `a` (a trailing `.` segment) is the same project.
    let again = table.open(&a.join(".")).unwrap();
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(first.root(), a.as_path());
    assert_eq!(counts.get(), (2, 0));
    assert_eq!(table.roots(), vec![b.clone(), a.clone()]);
}

#[test]
fn a_refused_open_is_the_openers_message_and_holds_nothing() {
    let tmp = TempDir::new("proj-refuse");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    let refused = table.open(&tmp.join("refused")).err().unwrap();
    assert!(refused.starts_with("cannot open "), "{refused}");
    assert!(table.roots().is_empty());
}

#[test]
fn a_closed_table_opens_nothing() {
    let tmp = TempDir::new("proj-closed");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    table.close_all();
    assert_eq!(
        table.open(&tmp.path).err().as_deref(),
        Some("The server is shutting down.")
    );
}
