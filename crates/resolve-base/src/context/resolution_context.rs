//! `ResolutionContext`: the read interface the resolvers call (fork `ResolutionContext` in `types.ts`).

use std::path::PathBuf;
use std::sync::Arc;

use super::split_lines::split_lines;
use ::shared::Node;

/// What the resolvers read from the graph and from disk. The store lane implements it over the database; tests use
/// `MemoryContext`. Every path but `project_root`'s is project-relative and `/`-separated, with no leading `./`; the project root is `""`.
/// Nodes come back in the order the index holds them.
pub trait ResolutionContext {
    /// Every node in a file.
    fn get_nodes_in_file(&self, file_path: &str) -> Vec<Node>;
    /// Every node with exactly this name.
    fn get_nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// `get_nodes_in_file`'s nodes, in the same order, as a shared slice. The default copies them out of
    /// `get_nodes_in_file` on every call. `StoreContext` remembers the slice, so a second call for the same file
    /// returns the same `Arc` while its memo still holds it (an LRU bounded by `MemoBounds::nodes_in_file`;
    /// `MemoBounds::none` remembers nothing).
    fn shared_nodes_in_file(&self, file_path: &str) -> Arc<[Node]> {
        self.get_nodes_in_file(file_path).into()
    }
    /// `get_nodes_by_name`'s nodes, in the same order, as a shared slice. The default copies them out of
    /// `get_nodes_by_name` on every call. `StoreContext` remembers the slice, so a second call for the same name
    /// returns the same `Arc` while its memo still holds it (an LRU bounded by `MemoBounds::nodes_by_name`;
    /// `MemoBounds::none` remembers nothing).
    fn shared_nodes_by_name(&self, name: &str) -> Arc<[Node]> {
        self.get_nodes_by_name(name).into()
    }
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
    /// A file's lines, indexed or not: `read_file`'s text split at `\n`, one trailing `\r` dropped from each line;
    /// `None` when the file cannot be read. The default splits on every call. `StoreContext` remembers the lines
    /// beside the file's text, so a second call for the same path returns the same `Arc` while its memo still holds
    /// them (an LRU bounded by `MemoBounds::file_text`; `MemoBounds::none` remembers nothing).
    fn read_lines(&self, path: &str) -> Option<Arc<[String]>> {
        self.read_file(path).as_deref().map(split_lines)
    }
    /// Whether a file exists. `StoreContext` also counts a directory, as the fork's `existsSync` does
    /// (index.ts:1037-1041); `MemoryContext` counts files only. On disk, `StoreContext` answers false for a path that
    /// leaves the project root lexically and does not resolve symlinks, so an in-root link to an outside file counts.
    fn file_exists(&self, path: &str) -> bool;
    /// Whether a directory exists on disk (`""` is the root).
    fn is_directory(&self, path: &str) -> bool;
    /// The names of the immediate subdirectories of a directory, sorted; empty when there are none.
    fn list_directories(&self, path: &str) -> Vec<String>;
    /// The nodes the node's resolved `extends` and `implements` edges point at, in edge order (the fork's
    /// `getSupertypeNodes`). Supertype edges grow while a batch resolves: a resolver that reads them (Swift's
    /// conformance walk) needs the `extends`/`implements` references resolved and recorded first, which is why they are
    /// prerequisites.
    fn get_supertype_nodes(&self, node_id: &str) -> Vec<Node>;
    /// The names of the node's `extends` and `implements` references that resolved to nothing, sorted (the fork's
    /// `getUnresolvedSupertypeNames`, which only lists the names Swift's walk can map; this lists all of them).
    fn get_unresolved_supertype_names(&self, node_id: &str) -> Vec<String>;
    /// A number held by one context that changes when that context's supertype edges or unresolved supertype names
    /// are recorded (`MemoryContext`) or forgotten (`StoreContext`) (the fork's `supertypeGen`, index.ts:420): a
    /// resolver may reuse a supertype answer it computed under the same number of the same context. Numbers from
    /// different contexts are not comparable. The node set is taken as fixed while a resolver reads the context, as
    /// the fork's name caches assume: the resolver borrows the context, so `MemoryContext::add_node`, which takes
    /// `&mut self`, cannot run meanwhile. The default 0 never changes, so an answer remembered under it is never
    /// invalidated: a context whose supertype answers change must override this.
    fn supertype_generation(&self) -> u64 {
        0
    }
    /// The project root as an absolute path on disk, for what lies outside the project-relative paths: a C/C++
    /// compilation database's absolute include directories, tsconfig `extends` and path-alias targets that leave the
    /// root, and the C# project-file listing. `None` (the default) for a context with no root on disk, such as
    /// `MemoryContext`.
    fn project_root(&self) -> Option<PathBuf> {
        None
    }
}
