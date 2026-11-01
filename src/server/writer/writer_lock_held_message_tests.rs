use super::{writer_lock_held_message, WriterLockInfo};
use std::path::Path;

#[test]
fn names_the_holder_and_what_to_do() {
    let holder = WriterLockInfo {
        pid: 42,
        mode: "builder".into(),
        started_at: 1,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    };
    let path = Path::new("/p/.codegraph/writer.pid");
    let text = writer_lock_held_message(Some(&holder), path);
    assert!(
        text.starts_with("CodeGraph writer lock held by PID 42 (builder mode). "),
        "{text}"
    );
    assert!(text.contains("`tessera daemon --stop`"), "{text}");
    assert!(text.ends_with("delete /p/.codegraph/writer.pid"), "{text}");
    let unknown = writer_lock_held_message(None, path);
    assert!(
        unknown.starts_with("CodeGraph writer lock held by another process. "),
        "{unknown}"
    );
}
