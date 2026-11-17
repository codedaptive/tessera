//! In-memory disk fixture: existence stays inside the root, while reads may leave it.
//! Explicit directories count as existing; file paths also make their parent directories answer `is_directory`.

use std::collections::HashSet;
use std::path::PathBuf;

use ::shared::Node;

use crate::context::{MemoryContext, ResolutionContext};
use crate::paths::escapes_root;

/// A `ResolutionContext` over in-memory files and directories under `root`; `file_exists` answers false for a
/// path that leaves the root, `read_file`, `is_directory` and `project_root` answer as the fixture was built.
pub struct DiskFake {
    files: MemoryContext,
    dirs: HashSet<String>,
    root: PathBuf,
}

impl DiskFake {
    /// `files` are (path, content) pairs under `root`; `dirs` are directories that exist without a file in them.
    pub fn new(root: &str, files: &[(&str, String)], dirs: &[&str]) -> DiskFake {
        let mut memory = MemoryContext::default();
        for (path, content) in files {
            memory.add_disk_file(path, content);
        }
        DiskFake {
            files: memory,
            dirs: dirs.iter().map(|dir| (*dir).to_string()).collect(),
            root: PathBuf::from(root),
        }
    }
}

impl ResolutionContext for DiskFake {
    fn get_nodes_in_file(&self, path: &str) -> Vec<Node> {
        self.files.get_nodes_in_file(path)
    }

    fn get_nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.files.get_nodes_by_name(name)
    }

    fn get_nodes_by_qualified_name(&self, name: &str) -> Vec<Node> {
        self.files.get_nodes_by_qualified_name(name)
    }

    fn get_node_by_id(&self, id: &str) -> Option<Node> {
        self.files.get_node_by_id(id)
    }

    fn get_all_files(&self) -> Vec<String> {
        self.files.get_all_files()
    }

    fn is_indexed_file(&self, path: &str) -> bool {
        self.files.is_indexed_file(path)
    }

    fn read_file(&self, path: &str) -> Option<String> {
        self.files.read_file(path)
    }

    fn file_exists(&self, path: &str) -> bool {
        !escapes_root(path) && (self.files.file_exists(path) || self.dirs.contains(path))
    }

    fn is_directory(&self, path: &str) -> bool {
        self.dirs.contains(path) || self.files.is_directory(path)
    }

    fn list_directories(&self, path: &str) -> Vec<String> {
        self.files.list_directories(path)
    }

    fn get_supertype_nodes(&self, id: &str) -> Vec<Node> {
        self.files.get_supertype_nodes(id)
    }

    fn get_unresolved_supertype_names(&self, id: &str) -> Vec<String> {
        self.files.get_unresolved_supertype_names(id)
    }

    fn project_root(&self) -> Option<PathBuf> {
        Some(self.root.clone())
    }
}
