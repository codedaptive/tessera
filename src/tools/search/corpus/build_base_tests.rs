use std::io::Read;

use super::build_base::build_base;
use super::corpus_test_support::kit_hits;
use crate::shared::test_support::TempDir;

fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

#[test]
fn the_base_is_renamed_into_place_in_wal_mode_with_every_posting() {
    let dir = TempDir::new("build-base");
    let path = dir.join("tessera-search-base-1.db");
    let docs = [
        ("n1", "a.ts", tokens("get user")),
        ("n2", "b.ts", tokens("set user user")),
    ];
    build_base(&path, &docs).unwrap();
    let mut header = [0u8; 20];
    std::fs::File::open(&path)
        .unwrap()
        .read_exact(&mut header)
        .unwrap();
    assert_eq!([header[18], header[19]], [2, 2], "WAL");
    assert!(!dir.join("tessera-search-base-1.db.tmp").exists());
    assert_eq!(kit_hits(&path, "user"), ["n1", "n2"]);
    assert_eq!(kit_hits(&path, "set"), ["n2"]);
}

#[test]
fn a_file_left_by_a_crashed_build_is_replaced() {
    let dir = TempDir::new("build-base-stale");
    let path = dir.join("tessera-search-base-1.db");
    std::fs::write(&path, b"stale").unwrap();
    std::fs::write(dir.join("tessera-search-base-1.db.tmp"), b"stale").unwrap();
    build_base(&path, &[("n1", "a.ts", tokens("x"))]).unwrap();
    assert_eq!(kit_hits(&path, "x"), ["n1"]);
}
