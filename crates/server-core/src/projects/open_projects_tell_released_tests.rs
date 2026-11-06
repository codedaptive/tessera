use super::{open_fake_project, OpenProjects};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[test]
fn tells_the_hook_each_root_in_order_and_without_a_hook_does_nothing() {
    let roots = [PathBuf::from("/a"), PathBuf::from("/b")];
    OpenProjects::new(open_fake_project(), None).tell_released(&roots);
    let told = Arc::new(Mutex::new(Vec::new()));
    let sink = told.clone();
    let table = OpenProjects::new(open_fake_project(), None).with_release_hook(Arc::new(
        move |root: &Path| sink.lock().unwrap().push(root.to_path_buf()),
    ));
    table.tell_released(&roots);
    assert_eq!(*told.lock().unwrap(), roots);
}
