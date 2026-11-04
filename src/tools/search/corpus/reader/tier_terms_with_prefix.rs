//! `tier_terms_with_prefix`: a range over a tier's vocabulary.

use super::tier_index::TierIndex;

/// Every term in `tier` that starts with `prefix`, in ascending byte order.
pub(super) fn tier_terms_with_prefix(tier: &TierIndex, prefix: &str) -> Vec<String> {
    tier.vocabulary[tier.vocabulary.partition_point(|term| term.as_str() < prefix)..]
        .iter()
        .take_while(|term| term.starts_with(prefix))
        .cloned()
        .collect()
}
