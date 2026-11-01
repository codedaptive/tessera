//! `StoreContext::remembered_files`: the store's file list read once, then answered from the memo; nothing when the
//! context does not remember files.

use super::{MemoBounds, StoreContext};
use crate::resolve::test_support::TempStore;
use crate::shared::{FileRecord, Language};
use crate::store::StoreBatch;

fn record(path: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: "h".into(),
        language: Language::Typescript,
        size: 1,
        modified_at: 0,
        indexed_at: 0,
        node_count: 0,
        errors: None,
        generated: None,
    }
}

#[test]
fn the_files_are_read_once_then_remembered() {
    let t = TempStore::new("remembered-files");
    let files = [record("b.ts"), record("a.ts")];
    let batch = StoreBatch { files: &files, ..StoreBatch::default() };
    t.store.write_batch(&batch).expect("write");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.remembered_files("m", |f| f.0.clone()), Some(vec!["a.ts".to_string(), "b.ts".to_string()]));
    assert_eq!(ctx.remembered_files("m", |f| f.1.contains("b.ts")), Some(true));
    assert_eq!(ctx.remembered_files("m", |f| f.1.contains("c.ts")), Some(false));
    let profile = ctx.profile();
    assert_eq!(profile.reads["all_files"].calls, 1);
    assert_eq!(profile.methods["m"].memo_hits, 2);
}

#[test]
fn a_context_that_does_not_remember_files_answers_none() {
    let t = TempStore::new("remembered-files-off");
    let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    assert_eq!(ctx.remembered_files("m", |f| f.0.len()), None);
    assert!(!ctx.profile().reads.contains_key("all_files"));
}
