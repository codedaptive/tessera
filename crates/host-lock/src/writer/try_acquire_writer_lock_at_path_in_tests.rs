#![cfg(unix)]

use super::test_lock_records::{put, record};
use super::test_project::project;
use super::{read_index_identity_at_database, try_acquire_writer_lock_at_path_in};
use super::{WriterAcquire, WriterLockInfo};
use std::os::unix::{fs::symlink, process::parent_id};

#[test]
fn named_folder_keeps_a_live_alias_holder_but_replaces_an_independent_copy() {
    let (tmp, root) = project("named-folder-acquire", "p");
    let db = ::store::location::database_path_in(&root, Some("sel"));
    let pid_path = root.join("sel/writer.pid");
    std::fs::create_dir(root.join("sel")).unwrap();
    std::fs::write(&db, "selected db").unwrap();
    let alias = tmp.join("alias");
    std::fs::create_dir(&alias).unwrap();
    symlink(root.join("sel"), alias.join("sel")).unwrap();
    let copy = tmp.join("copy");
    std::fs::create_dir_all(copy.join("sel")).unwrap();
    std::fs::copy(&db, copy.join("sel/tessera.db")).unwrap();
    let pid = parent_id();
    assert_ne!(pid, std::process::id());
    for (case, other, kept) in [("alias", &alias, true), ("independent copy", &copy, false)] {
        let holder = WriterLockInfo {
            root: Some(std::fs::canonicalize(other).unwrap().to_str().unwrap().into()),
            dir_id: Some("9:9".into()),
            db_id: Some("9:8".into()),
            ..record(pid)
        };
        put(&pid_path, &holder);
        let before = std::fs::read(&pid_path).unwrap();
        let got = try_acquire_writer_lock_at_path_in(&root, &pid_path, "builder", Some("sel"), || {
            read_index_identity_at_database(&db)
        })
        .unwrap();
        if kept {
            assert!(
                matches!(got, WriterAcquire::Taken { existing: Some(ref e), .. } if e.pid == pid),
                "{case}"
            );
            assert_eq!(std::fs::read(&pid_path).unwrap(), before, "{case}");
        } else {
            assert!(
                matches!(got, WriterAcquire::Acquired { ref info, .. } if info.pid == std::process::id()),
                "{case}"
            );
        }
        std::fs::remove_file(&pid_path).unwrap();
    }
}
