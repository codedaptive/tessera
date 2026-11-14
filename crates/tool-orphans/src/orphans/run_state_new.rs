//! `RunState::new`: a run with nothing read yet.

use super::run_state::RunState;
use super::{OrphansIo, OrphansStore};
use std::collections::HashMap;

impl<'a> RunState<'a> {
    /// A run over `store` and `io` with nothing read yet.
    pub(super) fn new(store: &'a dyn OrphansStore, io: &'a dyn OrphansIo) -> Self {
        Self {
            store,
            io,
            parsed_languages: Vec::new(),
            nodes: HashMap::new(),
            texts: HashMap::new(),
            lines: HashMap::new(),
            parses: HashMap::new(),
            parents: HashMap::new(),
            containing: HashMap::new(),
            groups: HashMap::new(),
            type_keys: HashMap::new(),
            uses: HashMap::new(),
            conformances: HashMap::new(),
            members: HashMap::new(),
            main_types: HashMap::new(),
        }
    }
}
