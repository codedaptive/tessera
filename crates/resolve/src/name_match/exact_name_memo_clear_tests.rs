//! `ExactNameMemo::clear` forgets the files read, the package-object scan and the JS local bindings.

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

#[test]
fn a_cleared_memo_forgets_js_local_bindings() {
    let memo = ExactNameMemo::default();
    memo.local_bindings.lock().unwrap().insert(("a.js".to_owned(), "x".to_owned()), true);
    memo.clear();
    assert!(memo.local_bindings.lock().unwrap().is_empty());
}
