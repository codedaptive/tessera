//! `IndexedProject::opened_stat`.

use super::index_stat::IndexStat;
use super::indexed_project::IndexedProject;

impl IndexedProject {
    /// The index files' stat taken as the project opened; `stat_index(self.db_path())` is the stat now.
    pub fn opened_stat(&self) -> IndexStat {
        self.opened_stat
    }
}
