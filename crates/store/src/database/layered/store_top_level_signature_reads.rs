//! `TopLevelSignatureReads for Store`: the top-level signature read on a single layer.

use ::shared::{Language, NodeKind};

use super::top_level_signature_reads::TopLevelSignatureReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::overlay::top_level_signature_nodes::TopLevelSignatureNodes;

/// The signatures of the nodes `TopLevelSignatureNodes for Store` answers, in its order.
impl TopLevelSignatureReads for Store {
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
