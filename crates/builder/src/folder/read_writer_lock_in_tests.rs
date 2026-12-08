//! Tests of `read_writer_lock_in` for a named folder: hand-written records in a temp root's named folder.

use repo_state::git::temp_dir;

use super::read_writer_lock_in;

#[test]
fn read_writer_lock_in_reads_only_this_root_record() {
    let root = temp_dir("read-lock-in");
    let canonical = std::fs::canonicalize(&root).unwrap();
    let this_root = format!(r#"{{"pid":4242,"mode":"test","startedAt":1,"root":"{}"}}"#, canonical.display());
    let rows: [(&str, Option<String>, Option<u32>); 5] = [
        ("this root", Some(this_root), Some(4242)),
        ("another root", Some(r#"{"pid":4242,"mode":"test","root":"/elsewhere"}"#.into()), None),
        ("no root", Some(r#"{"pid":4242,"mode":"test"}"#.into()), Some(4242)),
        ("not a record", Some("4242".into()), None),
        ("no file", None, None),
    ];
    std::fs::create_dir(canonical.join("cg-alt")).unwrap();
    let path = canonical.join("cg-alt/writer.pid");
    for (name, record, expected) in rows {
        let _ = std::fs::remove_file(&path);
        if let Some(record) = record {
            std::fs::write(&path, record).unwrap();
        }
        assert_eq!(read_writer_lock_in(&root, Some("cg-alt"), "writer.pid").map(|holder| holder.pid), expected, "{name}");
    }
}
