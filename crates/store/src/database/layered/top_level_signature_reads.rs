//! `TopLevelSignatureReads`: the signatures of top-level nodes that mention a name, read through a layer.

use ::shared::{Language, NodeKind};

use crate::database::base::store_error::StoreError;

/// The top-level signature read, a read of its own: deliberately not part of `IndexRead` or `NodeReads`, so
/// implementers of those outside this crate are not broken by it. `Store` answers one layer; `LayeredStore` answers
/// the stack, the base rows its overlay hides left out.
pub trait TopLevelSignatureReads {
    /// The signature of each node whose kind is one of `kinds`, whose language is one of `languages`, that is top
    /// level (`qualified_name == name`) and whose signature holds at least one of `names` as a case-sensitive
    /// substring; a node with no signature is never answered. Ordered by kind (its stored text), file path, start
    /// line and id, ascending and byte-wise. The fork's `getTopLevelSignaturesMentioning` has no `ORDER BY` and
    /// answers in scan order; its only caller asks whether any signature matches, so the order never changes that
    /// caller's answer. Any of the three lists empty answers nothing.
    fn top_level_signatures_mentioning(
        &self,
        kinds: &[NodeKind],
        languages: &[Language],
        names: &[&str],
    ) -> Result<Vec<String>, StoreError>;
}
