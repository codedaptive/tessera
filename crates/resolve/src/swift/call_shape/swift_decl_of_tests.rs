use std::sync::Arc;

use super::swift_decl_of::swift_decl_of;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

#[test]
fn a_project_type_and_an_extended_outside_one() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "A.swift",
        "class Leaf: Base {}\nextension Sequence: Marker {}\n",
    );
    let mut leaf = node(
        "1",
        NodeKind::Class,
        "Leaf",
        "Leaf",
        "A.swift",
        Language::Swift,
        1,
    );
    leaf.end_line = 1;
    let mut seq = node(
        "2",
        NodeKind::Class,
        "Sequence",
        "Sequence",
        "A.swift",
        Language::Swift,
        2,
    );
    seq.end_line = 2;
    ctx.add_node(leaf);
    ctx.add_node(seq);
    assert_eq!(
        swift_decl_of("Leaf", &ctx),
        (vec!["Base".to_string()], true)
    );
    assert_eq!(
        swift_decl_of("Sequence", &ctx),
        (vec!["Marker".to_string()], false)
    );
}

#[test]
fn std_and_system_types_bring_their_own_supers() {
    let ctx = MemoryContext::default();
    assert_eq!(
        swift_decl_of("Collection", &ctx),
        (vec!["Sequence".to_string()], false)
    );
    assert_eq!(
        swift_decl_of("UIButton", &ctx),
        (vec!["UIControl".to_string()], false)
    );
}

const PATH: &str = "M.swift";

/// A context holding one file whose `shared_nodes_by_name` hands out one stored allocation, as `StoreContext`'s memo
/// does, so a repeated question can reach a remembered answer.
struct SharedDecls {
    text: &'static str,
    decls: Arc<[Node]>,
}

impl ResolutionContext for SharedDecls {
    fn get_nodes_in_file(&self, _: &str) -> Vec<Node> {
        self.decls.to_vec()
    }
    fn get_nodes_by_name(&self, _: &str) -> Vec<Node> {
        self.decls.to_vec()
    }
    fn shared_nodes_by_name(&self, _: &str) -> Arc<[Node]> {
        Arc::clone(&self.decls)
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
        (path == PATH).then(|| self.text.to_string())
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
fn a_remembered_answer_is_used_only_for_the_same_declarations() {
    let decls = || -> Arc<[Node]> {
        let mut leaf = node("m", NodeKind::Class, "MemoLeaf", "MemoLeaf", PATH, Language::Swift, 1);
        leaf.end_line = 1;
        Arc::from(vec![leaf])
    };
    let first = decls();
    let read = SharedDecls { text: "class MemoLeaf: Base {}\n", decls: Arc::clone(&first) };
    // The same declarations over a file that names another supertype: the remembered answer stands.
    let same = SharedDecls { text: "class MemoLeaf: Changed {}\n", decls: Arc::clone(&first) };
    // New declarations (a new context's read of the name): the answer is read afresh.
    let fresh = SharedDecls { text: "class MemoLeaf: Other {}\n", decls: decls() };
    let rows: [(&SharedDecls, &str); 3] = [(&read, "Base"), (&same, "Base"), (&fresh, "Other")];
    for (row, (ctx, expected)) in rows.into_iter().enumerate() {
        assert_eq!(swift_decl_of("MemoLeaf", ctx), (vec![expected.to_string()], true), "row {row}");
    }
}
