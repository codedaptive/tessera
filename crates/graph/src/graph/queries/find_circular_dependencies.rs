//! `GraphQueryManager::find_circular_dependencies`: file dependency cycles.

use std::collections::HashSet;

use super::graph_query_manager::GraphQueryManager;

#[derive(Default)]
struct Search {
    cycles: Vec<Vec<String>>,
    visited: HashSet<String>,
    on_stack: HashSet<String>,
}

impl GraphQueryManager<'_> {
    /// Cycles in the file dependency graph, by depth-first search from each file in path order. A cycle is the
    /// run of file paths from the repeated file to the file that leads back to it; each file is searched from
    /// once, so a cycle is reported from the first file of it the search reaches.
    pub fn find_circular_dependencies(&self) -> Vec<Vec<String>> {
        let mut search = Search::default();
        for file in self.reader.all_files() {
            if !search.visited.contains(&file.path) {
                self.cycle_step(&file.path, Vec::new(), &mut search);
            }
        }
        search.cycles
    }

    fn cycle_step(&self, file_path: &str, path: Vec<String>, search: &mut Search) {
        if search.on_stack.contains(file_path) {
            if let Some(start) = path.iter().position(|p| p == file_path) {
                search.cycles.push(path[start..].to_vec());
            }
            return;
        }
        if !search.visited.insert(file_path.to_string()) {
            return;
        }
        search.on_stack.insert(file_path.to_string());
        for dep in self.get_file_dependencies(file_path) {
            let mut longer = path.clone();
            longer.push(file_path.to_string());
            self.cycle_step(&dep, longer, search);
        }
        search.on_stack.remove(file_path);
    }
}
