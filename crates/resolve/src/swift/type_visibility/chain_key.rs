//! `SwiftTypes::chain_key`: the supertype in a chain a member's owner names.

use super::chain::Chain;
use super::swift_types::SwiftTypes;

impl SwiftTypes<'_> {
    /// The path of the supertype in `chain` that `owner` names (`is_path`), or `None` when it names none (fork
    /// `chainKey`).
    pub(super) fn chain_key(&self, owner: &str, chain: &Chain) -> Option<String> {
        chain
            .iter()
            .map(|(p, _)| p)
            .find(|p| self.is_path(owner, p))
            .cloned()
    }
}
