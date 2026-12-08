use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// The hook reads the same table back (`roots`, which takes its lock): it returns only because the hook runs
/// with the lock let go. Each telling records the root and how many roots the table held then.
#[test]
fn the_hook_is_told_a_canonical_root_once_before_its_first_open_outside_the_lock() {
    let tmp = TempDir::new("proj-open-hook");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let told: Arc<Mutex<Vec<(PathBuf, usize)>>> = Arc::default();
    let back: Arc<OnceLock<Arc<OpenProjects>>> = Arc::default();
    let (sink, reader) = (told.clone(), back.clone());
    let table = Arc::new(
        OpenProjects::new(counting_opener(counts.clone()), None).with_open_hook(Arc::new(
            move |root: &Path| {
                let held = reader.get().map_or(usize::MAX, |t| t.roots().len());
                sink.lock().unwrap().push((root.to_path_buf(), held));
            },
        )),
    );
    assert!(back.set(table.clone()).is_ok());

    let rows: [(&str, PathBuf, bool, Vec<(PathBuf, usize)>); 3] = [
        ("first open, another spelling", a.join("."), true, vec![(a.clone(), 0)]),
        ("a held root", a.clone(), true, vec![(a.clone(), 0)]),
        ("a closed table", b.clone(), false, vec![(a.clone(), 0)]),
    ];
    for (name, path, opens, want) in rows {
        if !opens {
            table.close_all();
        }
        assert_eq!(table.open(&path).is_ok(), opens, "{name}");
        assert_eq!(*told.lock().unwrap(), want, "{name}");
    }
    assert_eq!(counts.get().0, 1, "one project opened");
}
