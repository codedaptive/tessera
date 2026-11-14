//! `ExactNameMemo::clear` forgets the files read and the package-object scan.

use std::collections::HashMap;

use super::exact_name_memo::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

#[test]
fn a_cleared_memo_reads_files_again() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.js", "first\n");
    let memo = ExactNameMemo::default();
    assert!(memo.file(&ctx, "a.js").is_some());
    ctx.add_file("a.js", "second\n");
    memo.clear();
    assert_eq!(memo.file(&ctx, "a.js").map(|f| f.text.clone()).as_deref(), Some("second\n"));
}

#[test]
fn a_cleared_memo_scans_package_objects_again() {
    let memo = ExactNameMemo::default();
    memo.package_objects(|| HashMap::from([("first".to_owned(), Vec::new())]));
    memo.clear();
    let rescanned = memo.package_objects(|| HashMap::from([("second".to_owned(), Vec::new())]));
    assert!(rescanned.contains_key("second") && !rescanned.contains_key("first"));
}
