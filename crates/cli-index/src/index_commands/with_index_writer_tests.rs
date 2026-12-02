use super::with_index_writer;
use ::shared::git::canonical_with_missing_tail;
use ::shared::test_support::TempDir;
use ::store::location::database_path;
use ::host_lock::writer::read_writer_lock;
use ::host_lock::writer::WRITER_LOCK_FILE;

#[test]
fn zit_command_owns_the_writer_for_work_and_releases_it_on_error() {
    let tmp = TempDir::new("cli-writer");
    let db_path = canonical_with_missing_tail(&database_path(&tmp.path));
    let error = with_index_writer(&tmp.path, &db_path, "sync", || -> std::io::Result<()> {
        assert_eq!(read_writer_lock(&tmp.path, WRITER_LOCK_FILE).unwrap().mode, "sync");
        Err(std::io::Error::other("failed sync"))
    }).unwrap_err();
    assert_eq!(error.to_string(), "failed sync");
    assert!(read_writer_lock(&tmp.path, WRITER_LOCK_FILE).is_none());
}

#[cfg(unix)]
#[test]
fn zit_selected_target_writer_is_released_where_taken_after_retarget() {
    // `.codegraph` is a symlink to the selected folder; the work relinks it to another folder before failing, and
    // the release must still remove the writer lock from the folder it was taken in.
    let tmp = TempDir::new("cli-writer-retarget");
    let selected = tmp.join("selected");
    let retargeted = tmp.join("retargeted");
    let link = tmp.join(".codegraph");
    std::fs::create_dir_all(&selected).unwrap();
    std::fs::create_dir_all(&retargeted).unwrap();
    std::os::unix::fs::symlink(&selected, &link).unwrap();
    let db_path = canonical_with_missing_tail(&database_path(&tmp.path));
    let error = with_index_writer(&tmp.path, &db_path, "sync", || -> std::io::Result<()> {
        assert!(selected.join(WRITER_LOCK_FILE).is_file());
        std::fs::remove_file(&link)?;
        std::os::unix::fs::symlink(&retargeted, &link)?;
        Err(std::io::Error::other("failed sync"))
    }).unwrap_err();
    assert_eq!(error.to_string(), "failed sync");
    assert!(!selected.join(WRITER_LOCK_FILE).exists(), "the writer was left in the folder it was taken in");
}
