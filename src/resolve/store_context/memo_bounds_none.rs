//! `MemoBounds::none`.

use super::MemoBounds;

impl MemoBounds {
    /// Every memo off: each call reads the store or the disk (a profile's baseline).
    pub fn none() -> Self {
        MemoBounds {
            nodes_by_name: 0,
            nodes_in_file: 0,
            nodes_by_qualified_name: 0,
            node_by_id: 0,
            file_text: 0,
            disk_probes: 0,
            supertypes: 0,
            all_files: false,
        }
    }
}
