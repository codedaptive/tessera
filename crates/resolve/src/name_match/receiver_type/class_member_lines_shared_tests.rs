//! A class's member-declaration lines, remembered while the context hands out the same file lines.

use std::sync::Arc;

use super::class_member_lines_shared::class_member_lines_shared;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

const PATH: &str = "a/K.kt";

/// A context holding one file whose `read_lines` hands out one stored allocation, as `StoreContext`'s memo does, so
/// a repeated question can reach a remembered answer. It holds no nodes.
struct SharedLines(Arc<[String]>);

impl SharedLines {
    fn new(lines: &[&str]) -> Self {
        SharedLines(lines.iter().map(|l| l.to_string()).collect())
    }
}

impl ResolutionContext for SharedLines {
    fn get_nodes_in_file(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_nodes_by_qualified_name(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_node_by_id(&self, _: &str) -> Option<Node> {
        None
    }
    fn get_all_files(&self) -> Vec<String> {
        vec![PATH.to_string()]
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        path == PATH
    }
    fn read_file(&self, path: &str) -> Option<String> {
        (path == PATH).then(|| self.0.join("\n"))
    }
    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        (path == PATH).then(|| Arc::clone(&self.0))
    }
    fn file_exists(&self, path: &str) -> bool {
        path == PATH
    }
    fn is_directory(&self, _: &str) -> bool {
        false
    }
    fn list_directories(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
    fn get_supertype_nodes(&self, _: &str) -> Vec<Node> {
        Vec::new()
    }
    fn get_unresolved_supertype_names(&self, _: &str) -> Vec<String> {
        Vec::new()
    }
}

#[test]
fn remembered_lines_are_used_only_for_the_same_file_lines() {
    let first = SharedLines::new(&["class K {", " val a: A // note", "}"]);
    let changed = SharedLines::new(&["class K {", " val b: B", "}"]);
    let mut cls = node("k", NodeKind::Class, "K", "K", PATH, Language::Kotlin, 1);
    cls.end_line = 3;
    // (context, expected lines, whether the answer is the previous row's very allocation): a cold read, a repeat the
    // memo answers, then the file changed under the same path and range.
    let rows: [(&SharedLines, [(&str, u32); 3], bool); 3] = [
        (&first, [("class K {", 0), (" val a: A ", 1), ("}", 1)], false),
        (&first, [("class K {", 0), (" val a: A ", 1), ("}", 1)], true),
        (&changed, [("class K {", 0), (" val b: B", 1), ("}", 1)], false),
    ];
    let mut previous: Option<Arc<[(String, u32)]>> = None;
    for (row, (ctx, expected, same)) in rows.into_iter().enumerate() {
        let got = class_member_lines_shared(&cls, ctx);
        let texts: Vec<(&str, u32)> = got.iter().map(|(t, d)| (t.as_str(), *d)).collect();
        assert_eq!(texts, expected, "row {row}");
        let shared = previous.as_ref().is_some_and(|p| Arc::ptr_eq(p, &got));
        assert_eq!(shared, same, "row {row}");
        previous = Some(got);
    }
}
