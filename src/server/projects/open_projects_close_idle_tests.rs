use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use crate::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn closes_the_projects_idle_past_the_timeout_and_keeps_the_rest() {
    let tmp = TempDir::new("proj-idle");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(
        counting_opener(counts.clone()),
        Some(Duration::from_secs(600)),
    );
    drop(table.open(&a).unwrap());
    let a_used = Instant::now();
    assert!(table
        .close_idle(a_used + Duration::from_secs(300))
        .is_empty());
    std::thread::sleep(Duration::from_millis(20));
    drop(table.open(&b).unwrap());
    let closed = table.close_idle(a_used + Duration::from_secs(600));
    assert_eq!(closed, vec![a.clone()]);
    assert_eq!(table.roots(), vec![b.clone()]);
    assert_eq!(counts.get(), (2, 1));
}

#[test]
fn a_project_in_use_or_a_table_with_no_timeout_closes_nothing() {
    let tmp = TempDir::new("proj-idle-busy");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::ZERO));
    let in_use = table.open(&tmp.path).unwrap();
    assert!(table.close_idle(Instant::now()).is_empty());
    drop(in_use);
    assert_eq!(table.close_idle(Instant::now()), vec![tmp.path.clone()]);
    let never = OpenProjects::new(counting_opener(counts), None);
    drop(never.open(&tmp.path).unwrap());
    let far = Instant::now() + Duration::from_secs(1_000_000);
    assert!(never.close_idle(far).is_empty());
}
