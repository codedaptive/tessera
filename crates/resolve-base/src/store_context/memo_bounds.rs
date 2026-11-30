//! `MemoBounds`: how many answers each of a `StoreContext`'s memos may hold.

/// The entry limits of a `StoreContext`'s per-run memos, each an LRU (`MemoBounds::default()` is the fork's sizes;
/// `MemoBounds::none()` turns every memo off). Each limit counts answers, not nodes: one name's answer is every
/// node of that name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoBounds {
    /// `get_nodes_by_name` answers, by name, and `get_nodes_by_lower_name` answers, by lowered name. Above 0 it also
    /// keeps the known-names set, so a name no node has is answered without a read by name; 0 turns that off too, so
    /// `MemoBounds::none()` reads on every call.
    pub nodes_by_name: usize,
    /// `get_nodes_in_file` answers, by file.
    pub nodes_in_file: usize,
    /// `get_nodes_by_qualified_name` answers, by qualified name.
    pub nodes_by_qualified_name: usize,
    /// `get_node_by_id` answers, by id; an id with no node is remembered too.
    pub node_by_id: usize,
    /// `read_file` answers (a file's whole text) and `read_lines` answers, by path.
    pub file_text: usize,
    /// Each of `file_exists`, `is_directory` and `list_directories`: answers by path, per method.
    pub disk_probes: usize,
    /// Each of `get_supertype_nodes` and `get_unresolved_supertype_names`: answers by node id, per method.
    pub supertypes: usize,
    /// Whether `get_all_files` reads the store once, and `is_indexed_file` and `indexed_files_by_stem` answer from
    /// that list.
    pub all_files: bool,
}
