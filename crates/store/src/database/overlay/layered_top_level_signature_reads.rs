//! `TopLevelSignatureReads for LayeredStore`: the top-level signature read over a stack.

use ::shared::{Language, NodeKind};

use super::layered_store::LayeredStore;
use super::top_level_signature_nodes::TopLevelSignatureNodes;
use crate::database::base::store_error::StoreError;
use crate::database::layered::TopLevelSignatureReads;

/// The signatures of the nodes `TopLevelSignatureNodes for LayeredStore` answers, in its order.
impl TopLevelSignatureReads for LayeredStore {
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError> {
        let nodes = self.top_level_signature_nodes(kinds, languages, names)?;
        Ok(nodes.into_iter().filter_map(|node| node.signature).collect())
    }
}
