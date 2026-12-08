use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// With `CODEGRAPH_DIR` unset in the test process, the server's own folder is `.codegraph` (key None).
#[test]
fn the_hook_is_told_the_root_and_folder_of_each_row_let_go() {
    let tmp = TempDir::new("proj-hook-in");
    let root = tmp.path.clone();
    let counts = Arc::new(Counts::default());
    let told: Arc<Mutex<Vec<(PathBuf, Option<String>)>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = told.clone();
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)))
        .with_opener_in(counting_opener_in(counts, Arc::new(Mutex::new(Vec::new()))))
        .with_release_hook_in(Arc::new(move |root: &Path, folder: Option<&str>| {
            sink.lock().unwrap().push((root.to_path_buf(), folder.map(str::to_string)))
        }));
    drop(table.open_in(&root, Some(".codegraph-x")).unwrap());
    let closed = table.close_idle(Instant::now() + Duration::from_secs(60));
    assert_eq!(closed, [root.clone()]);
    assert!(!table.release_in(&root, Some(".codegraph-y")));
    drop(table.open(&root).unwrap());
    table.close_all();
    assert_eq!(
        *told.lock().unwrap(),
        [
            (root.clone(), Some(".codegraph-x".to_string())),
            (root.clone(), Some(".codegraph-y".to_string())),
            (root, None),
        ]
    );
}
