//! `NodeReads`: node lookups.

use ::shared::{Node, NodeKind};

use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};

/// The node lookups readers make today: resolve-base's `StoreContext` (crates/resolve-base/src/store_context),
/// resolve's synthesis and store driver (crates/resolve/src/synthesis, src/store_driver), graph's
/// `StoreGraphReader` (crates/graph/src/graph/store_reader), search's ranking (crates/search/src/search/rank),
/// tool-support, tool-explore and tool-grep. On a single layer each method answers as the `Store` method of the
/// same name.
pub trait NodeReads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError>;
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_file(&self, file_path: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_qualified_name(&self, qualified_name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_lower_name(&self, name: &str) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name_prefix(&self, prefix: &str, limit: usize) -> Result<Vec<Node>, StoreError>;
    fn nodes_by_name_substring(
        &self,
        substring: &str,
        options: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError>;
}
