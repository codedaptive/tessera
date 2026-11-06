use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use crate::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A table over `counts` whose hook records each root it is told of, and whether the project had closed by then.
fn hooked(
    counts: Arc<Counts>,
    idle: Option<Duration>,
) -> (OpenProjects, Arc<Mutex<Vec<(PathBuf, usize)>>>) {
    let told = Arc::new(Mutex::new(Vec::new()));
    let (sink, seen) = (told.clone(), counts.clone());
    let table = OpenProjects::new(counting_opener(counts), idle).with_release_hook(Arc::new(
        move |root: &Path| {
            let closed = seen.get().1;
            sink.lock().unwrap().push((root.to_path_buf(), closed));
        },
    ));
    (table, told)
}

#[test]
fn a_release_tells_the_hook_after_the_project_closed_and_also_for_a_root_it_did_not_hold() {
    let tmp = TempDir::new("proj-hook-release");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let (table, told) = hooked(counts.clone(), None);
    drop(table.open(&a).unwrap());
    assert!(told.lock().unwrap().is_empty(), "an open tells nothing");
    assert!(table.release(&a.join("x/..")));
    assert!(!table.release(&b));
    assert_eq!(*told.lock().unwrap(), [(a, 1), (b, 1)]);
}

#[test]
fn an_idle_close_and_the_shutdown_close_tell_the_hook_of_each_root() {
    let tmp = TempDir::new("proj-hook-close");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let (table, told) = hooked(counts.clone(), Some(Duration::from_secs(60)));
    drop(table.open(&a).unwrap());
    assert!(table.close_idle(Instant::now()).is_empty());
    assert!(
        told.lock().unwrap().is_empty(),
        "nothing closed, nothing told"
    );
    let closed = table.close_idle(Instant::now() + Duration::from_secs(61));
    assert_eq!(closed, [a.clone()]);
    drop(table.open(&b).unwrap());
    table.close_all();
    assert_eq!(*told.lock().unwrap(), [(a, 1), (b, 2)]);
}

#[test]
fn a_table_without_a_hook_closes_as_before() {
    let tmp = TempDir::new("proj-hook-none");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), None);
    drop(table.open(&tmp.path).unwrap());
    table.close_all();
    assert_eq!(counts.get(), (1, 1));
}
