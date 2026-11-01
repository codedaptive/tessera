//! `Store::all_files`: by path.

use crate::store::database::test_store::seeded;

#[test]
fn lists_every_file_by_path() {
    let (_dir, store) = seeded("all-files");
    let paths: Vec<String> = store
        .all_files()
        .expect("read")
        .into_iter()
        .map(|f| f.path)
        .collect();
    assert_eq!(paths, ["a.ts", "b.ts"]);
}
