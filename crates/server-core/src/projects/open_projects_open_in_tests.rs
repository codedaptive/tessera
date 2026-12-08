use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

/// With `CODEGRAPH_DIR` unset in the test process, the server's own folder is `.codegraph`.
#[test]
fn one_root_holds_a_row_per_data_folder_each_from_its_own_opener() {
    let tmp = TempDir::new("proj-open-in");
    let a = tmp.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let (counts, names) = (Arc::new(Counts::default()), Arc::new(Mutex::new(Vec::new())));
    let table = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), names.clone()));
    let own = table.open(&a).unwrap();
    let x = table.open_in(&a, Some(".codegraph-x")).unwrap();
    let y = table.open_in(&a, Some(".codegraph-y")).unwrap();
    let x_again = table.open_in(&a.join("."), Some(".codegraph-x")).unwrap();
    let named_own = table.open_in(&a, Some(".codegraph")).unwrap();
    let unset = table.open_in(&a, None).unwrap();
    assert!(Arc::ptr_eq(&x, &x_again));
    assert!(Arc::ptr_eq(&own, &named_own) && Arc::ptr_eq(&own, &unset));
    assert!(!Arc::ptr_eq(&x, &y) && !Arc::ptr_eq(&own, &x));
    assert_eq!(own.root(), a.as_path());
    assert_eq!(x.root(), a.join(".codegraph-x").as_path());
    assert_eq!(*names.lock().unwrap(), [".codegraph-x", ".codegraph-y"]);
    assert_eq!(counts.get(), (3, 0));
    let folders: Vec<Option<String>> =
        table.table.lock().unwrap().rows.iter().map(|r| r.folder.clone()).collect();
    assert_eq!(folders, [Some(".codegraph-y".into()), Some(".codegraph-x".into()), None]);
}

#[test]
fn another_folder_without_an_opener_for_it_is_refused_and_holds_nothing() {
    let tmp = TempDir::new("proj-open-in-none");
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    assert_eq!(
        table.open_in(&tmp.path, Some(".codegraph-x")).err().as_deref(),
        Some("This server cannot open an index in the folder .codegraph-x.")
    );
    assert!(table.roots().is_empty());
}
