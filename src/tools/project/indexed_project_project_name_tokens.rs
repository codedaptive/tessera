//! The project names already captured by the shared search settings at open.

use std::collections::HashSet;

use super::IndexedProject;

impl IndexedProject {
    pub(crate) fn project_name_tokens(&self) -> Option<&HashSet<String>> {
        self.search_options.project_name_tokens.as_ref()
    }
}
