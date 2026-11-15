//! Every destination an href names (fork frameworks/expo-router.ts:297-300).

use super::HrefLiteral;

/// The href itself first, then each of its alternates in order.
pub(crate) fn href_arms(href: &HrefLiteral) -> Vec<&HrefLiteral> {
    std::iter::once(href).chain(&href.alternates).collect()
}
