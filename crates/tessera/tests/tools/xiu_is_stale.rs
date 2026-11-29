use ::shared::{test_support::TempDir, FileRecord, Language};
use ::source_files::{hash_content, indexed_hash_input, stat_of, MAX_SOURCE_FILE_SIZE_BYTES};
use ::tool_support::handlers::xiu::is_stale;

#[test]
fn zit_is_stale() {
    let dir = TempDir::new("xiu-is-stale");
    // name, bytes, record present, missing path, size delta, mtime delta, matching hash, oversize, expected
    let cases: &[(&str, &[u8], bool, bool, u64, i64, bool, bool, bool)] = &[
        ("unindexed", b"abc", false, false, 0, 0, true, false, true),
        ("missing", b"abc", true, true, 0, 0, true, false, false),
        (
            "equal-stat-and-hash",
            b"abc",
            true,
            false,
            0,
            0,
            true,
            false,
            false,
        ),
        (
            "equal-stat-different-hash",
            b"abc",
            true,
            false,
            0,
            0,
            false,
            false,
            false,
        ),
        (
            "size-diff-same-content",
            b"abc",
            true,
            false,
            1,
            0,
            true,
            false,
            false,
        ),
        (
            "size-diff-changed-content",
            b"abc",
            true,
            false,
            1,
            0,
            false,
            false,
            true,
        ),
        (
            "mtime-diff-same-content",
            b"abc",
            true,
            false,
            0,
            1,
            true,
            false,
            false,
        ),
        (
            "mtime-diff-changed-content",
            b"abc",
            true,
            false,
            0,
            1,
            false,
            false,
            true,
        ),
        (
            "lossy-indexed-content",
            &[0xff, 0xfe, b'a'],
            true,
            false,
            0,
            1,
            true,
            false,
            false,
        ),
        (
            "lossy-indexed-changed",
            &[0xff, 0xfe, b'a'],
            true,
            false,
            0,
            1,
            false,
            false,
            true,
        ),
        (
            "oversize-indexed-stamp",
            b"abc",
            true,
            false,
            0,
            1,
            true,
            true,
            false,
        ),
    ];
    for &(
        name,
        bytes,
        has_record,
        missing,
        size_delta,
        mtime_delta,
        matching_hash,
        oversize,
        expected,
    ) in cases
    {
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        if oversize {
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .unwrap()
                .set_len(MAX_SOURCE_FILE_SIZE_BYTES + 1)
                .unwrap();
        }
        let metadata = std::fs::metadata(&path).unwrap();
        let stat = stat_of(&metadata, metadata.len());
        let indexed_text =
            indexed_hash_input(stat.size, || String::from_utf8_lossy(bytes).into_owned());
        let record = FileRecord {
            path: name.into(),
            content_hash: hash_content(if matching_hash {
                &indexed_text
            } else {
                "different indexed text"
            }),
            language: Language::Rust,
            size: stat.size + size_delta,
            modified_at: stat.modified_at + mtime_delta,
            indexed_at: 0,
            node_count: 0,
            errors: None,
            generated: Some(false),
        };
        let path = if missing { dir.join("absent") } else { path };
        assert_eq!(
            is_stale(has_record.then_some(&record), &path),
            expected,
            "{name}"
        );
    }
}
