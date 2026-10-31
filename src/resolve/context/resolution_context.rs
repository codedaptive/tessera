//! `ResolutionContext`: the read interface the resolvers call (fork `ResolutionContext` in `types.ts`).

use crate::shared::Node;

/// What the resolvers read from the graph and from disk. The store lane implements it over the database; tests use
/// `MemoryContext`. Every path is project-relative and `/`-separated, with no leading `./`; the project root is `""`.
/// Nodes come back in the order the index holds them.
pub trait ResolutionContext {
    /// Every node in a file.
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node>;
    /// Every node with exactly this name.
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// Every node with exactly this qualified name.
    fn get_nodes_by_qualified_name(&self, qualified_name: &str) -> Vec<Node>;
    /// The node with this id.
    fn get_node_by_id(&self, id: &str) -> Option<Node>;
    /// The indexed files, sorted.
    fn get_all_files(&self) -> Vec<String>;
    /// Whether the path is one of the files the index holds.
    fn is_indexed_file(&self, path: &str) -> bool;
    /// A file's text, indexed or not (a tsconfig, a package.json).
    fn read_file(&self, path: &str) -> Option<String>;
    /// Whether a FILE exists on disk, indexed or not (`node_modules` too). A directory is not a file.
    fn file_exists(&self, path: &str) -> bool;
    /// Whether a directory exists on disk (`""` is the root).
    fn is_directory(&self, path: &str) -> bool;
    /// The names of the immediate subdirectories of a directory, sorted; empty when there are none.
    fn list_directories(&self, path: &str) -> Vec<String>;
}
