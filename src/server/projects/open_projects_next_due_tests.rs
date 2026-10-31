use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use crate::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn the_least_recently_used_project_is_due_first() {
    let tmp = TempDir::new("proj-due");
    let idle = Duration::from_secs(60);
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), Some(idle));
    assert_eq!(table.next_due(&table.table.lock().unwrap()), None);
    let before = Instant::now();
    drop(table.open(&tmp.path).unwrap());
    let due = table.next_due(&table.table.lock().unwrap()).unwrap();
    assert!(due >= before + idle && due <= Instant::now() + idle);
    let never = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    drop(never.open(&tmp.path).unwrap());
    assert_eq!(never.next_due(&never.table.lock().unwrap()), None);
}
