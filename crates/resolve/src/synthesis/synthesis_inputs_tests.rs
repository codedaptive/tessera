use super::synthesis_inputs;
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::Node;

struct MissingFileContext {
    inner: MemoryContext,
}

impl ResolutionContext for MissingFileContext {
    fn get_all_files(&self) -> Vec<String> {
        vec!["a-missing.go".into(), "b-present.rs".into()]
    }
    fn read_file(&self, path: &str) -> Option<String> {
        self.inner.read_file(path)
    }
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.inner.get_nodes_in_file(path)
    }
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_name(name)
    }
    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.inner.get_nodes_by_qualified_name(name)
    }
    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.get_node_by_id(id)
    }
    fn is_indexed_file(&self, path: &str) -> bool {
        self.get_all_files().iter().any(|file| file == path)
    }
    fn file_exists(&self, path: &str) -> bool {
        self.inner.file_exists(path)
    }
    fn is_directory(&self, path: &str) -> bool {
        self.inner.is_directory(path)
    }
    fn list_directories(&self, path: &str) -> Vec<String> {
        self.inner.list_directories(path)
    }
    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.inner.get_supertype_nodes(id)
    }
    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.inner.get_unresolved_supertype_names(id)
    }
}

#[test]
fn synthesis_wiring_inputs_include_matching_indexed_files_in_context_order() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("z.go", "");
    ctx.add_file("a.rs", "impl A {}");
    ctx.add_file("b.rs", "fn main() {}");
    ctx.add_file("c.rs", "implementation");
    ctx.add_disk_file("not-indexed.go", "");

    assert_eq!(synthesis_inputs(&ctx), vec!["a.rs", "z.go"]);
}

#[test]
fn synthesis_wiring_inputs_exclude_unreadable_files_even_when_go() {
    let mut inner = MemoryContext::default();
    inner.add_file("b-present.rs", "trait T {}");
    let ctx = MissingFileContext { inner };

    assert_eq!(synthesis_inputs(&ctx), vec!["b-present.rs"]);
}
