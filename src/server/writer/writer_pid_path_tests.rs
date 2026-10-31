use super::test_project::project;
use super::{writer_pid_path, WRITER_LOCK_FILE};

#[test]
fn is_in_the_projects_index_folder_by_its_real_path() {
    let (tmp, root) = project("writer-path", "p");
    let link = tmp.join("link");
    std::os::unix::fs::symlink(&root, &link).unwrap();
    let real = std::fs::canonicalize(&root).unwrap();
    assert_eq!(
        writer_pid_path(&link, WRITER_LOCK_FILE),
        real.join(".codegraph/writer.pid")
    );
    // A root that does not exist stays as written.
    let missing = tmp.join("missing");
    assert_eq!(
        writer_pid_path(&missing, "rebuild.pid"),
        missing.join(".codegraph/rebuild.pid")
    );
}
