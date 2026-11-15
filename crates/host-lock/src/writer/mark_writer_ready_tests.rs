use super::test_project::project;
use super::{mark_writer_ready, read_writer_lock, try_acquire_writer_lock, WRITER_LOCK_FILE};

#[test]
fn rit_the_holder_marks_its_record_ready_keeping_its_stamp() {
    let (_tmp, root) = project("ready", "p");
    try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
    let before = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
    mark_writer_ready(&root).unwrap();
    let after = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
    assert_eq!(after.ready, Some(true));
    assert_eq!(after.root, before.root);
    assert_eq!(after.pid_start, before.pid_start);
}
