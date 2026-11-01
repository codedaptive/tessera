use std::fs;
use std::path::PathBuf;

use super::{read_bounded_source, stat_of, MAX_SOURCE_FILE_SIZE_BYTES};

fn source_file(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-bounded-{}-{name}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("source.ts");
    fs::write(&file, bytes).unwrap();
    file
}

#[test]
fn returns_the_bytes_up_to_the_limit_and_none_past_it() {
    let limit = MAX_SOURCE_FILE_SIZE_BYTES as usize;
    for size in [0, 100, limit, limit + 1] {
        let file = source_file(&format!("size{size}"), &vec![b'a'; size]);
        let read = read_bounded_source(&file).unwrap();
        assert_eq!(read.stat.size, size as u64);
        if size > limit {
            assert!(read.bytes.is_none(), "{size}");
        } else {
            assert_eq!(read.bytes.as_ref().map(Vec::len), Some(size));
        }
        fs::remove_dir_all(file.parent().unwrap()).unwrap();
    }
}

#[test]
fn returns_multibyte_source_byte_for_byte() {
    let text = "export const greeting = \"こんにちは 🌿\";";
    let file = source_file("multibyte", text.as_bytes());
    assert_eq!(read_bounded_source(&file).unwrap().bytes.unwrap(), text.as_bytes());
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn records_the_modified_time_in_whole_milliseconds() {
    let file = source_file("mtime", b"x");
    let read = read_bounded_source(&file).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    assert!(read.stat.modified_at > 0 && read.stat.modified_at <= now);
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn stat_of_gives_the_size_passed_and_the_whole_ms_mtime_read_bounded_source_records() {
    let file = source_file("stat-of", b"hello");
    let metadata = fs::metadata(&file).unwrap();
    let stat = stat_of(&metadata, 42);
    assert_eq!(stat.size, 42);
    let mtime_ms = metadata.modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64;
    assert_eq!(stat.modified_at, mtime_ms);
    assert_eq!(stat_of(&metadata, metadata.len()), read_bounded_source(&file).unwrap().stat);
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn refuses_a_directory() {
    let file = source_file("dir", b"x");
    let err = read_bounded_source(file.parent().unwrap()).unwrap_err();
    assert_eq!(err.to_string(), "Source path is not a regular file");
    fs::remove_dir_all(file.parent().unwrap()).unwrap();
}

#[test]
fn a_missing_path_is_not_found() {
    let err = read_bounded_source(std::path::Path::new("/nonexistent/tessera/x.ts")).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::NotFound);
}
