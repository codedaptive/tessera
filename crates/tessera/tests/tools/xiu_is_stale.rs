use ::shared::{test_support::TempDir, FileRecord, Language};
use ::source_files::{hash_content, indexed_hash_input, stat_of, MAX_SOURCE_FILE_SIZE_BYTES};
use ::tool_support::handlers::xiu::is_stale;

fn stale_case(name: &str, bytes: &[u8], has_record: bool, path_kind: &str, size_delta: u64, mtime_delta: i64, matching_hash: bool, oversize: bool, expected: bool) {
    let dir = TempDir::new("xiu-is-stale");
    let path = dir.join("indexed");
    std::fs::write(&path, bytes).unwrap();
    if oversize {
        std::fs::OpenOptions::new().write(true).open(&path).unwrap()
            .set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
    }
    let metadata = std::fs::metadata(&path).unwrap();
    let stat = stat_of(&metadata, metadata.len());
    let indexed_text = indexed_hash_input(stat.size, || String::from_utf8_lossy(bytes).into_owned());
    let record = FileRecord {
        path: name.into(),
        content_hash: hash_content(if matching_hash { &indexed_text } else { "different indexed text" }),
        language: Language::Rust,
        size: stat.size + size_delta,
        modified_at: stat.modified_at + mtime_delta,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: Some(false),
    };
    let path = match path_kind {
        "gone" => dir.join("absent"),
        "not-directory" => path.join("child"),
        "dangling" => {
            let link = dir.join("link");
            std::os::unix::fs::symlink(dir.join("absent"), &link).unwrap();
            link
        }
        _ => path,
    };
    assert_eq!(is_stale(has_record.then_some(&record), &path), expected, "{name}");
}

macro_rules! stale_cases {
    ($($name:ident: ($bytes:expr, $record:expr, $path:expr, $size:expr, $mtime:expr, $hash:expr, $oversize:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { stale_case(stringify!($name), $bytes, $record, $path, $size, $mtime, $hash, $oversize, $expected); })+
    };
}

stale_cases! {
    zit_is_stale_unindexed: (b"abc", false, "file", 0, 0, true, false, true),
    zit_is_stale_record_present_path_gone: (b"abc", true, "gone", 0, 0, true, false, true),
    zit_is_stale_folder_turned_into_file: (b"abc", true, "not-directory", 0, 0, true, false, true),
    zit_is_stale_dangling_symlink: (b"abc", true, "dangling", 0, 0, true, false, false),
    zit_is_stale_equal_stat_and_hash: (b"abc", true, "file", 0, 0, true, false, false),
    zit_is_stale_equal_stat_different_hash: (b"abc", true, "file", 0, 0, false, false, true),
    zit_is_stale_size_diff_same_content: (b"abc", true, "file", 1, 0, true, false, false),
    zit_is_stale_size_diff_changed_content: (b"abc", true, "file", 1, 0, false, false, true),
    zit_is_stale_mtime_diff_same_content: (b"abc", true, "file", 0, 1, true, false, false),
    zit_is_stale_mtime_diff_changed_content: (b"abc", true, "file", 0, 1, false, false, true),
    zit_is_stale_lossy_indexed_content: (&[0xff, 0xfe, b'a'], true, "file", 0, 1, true, false, false),
    zit_is_stale_lossy_indexed_changed: (&[0xff, 0xfe, b'a'], true, "file", 0, 1, false, false, true),
    zit_is_stale_oversize_indexed_stamp: (b"abc", true, "file", 0, 1, true, true, false),
}
