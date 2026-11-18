//! `@ConfigurationProperties` prefix bindings (fork 4fdda779 src/resolution/frameworks/java.ts:69-89).

use super::canonical_config_key::canonical_config_key;
use super::spring_config_constants::spring_config_constants;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};

/// For a `{prefix}:prefix` reference, the config key under `prefix` (relaxed binding: `canonical_config_key` of
/// both) with the shortest canonical key, the first on a tie, at 0.85: the closest binding point, since there is no
/// node for a subtree. `None` for another reference or when no key is under the prefix.
pub(super) fn resolve_config_prefix(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let prefix = canonical_config_key(r.reference_name.strip_suffix(":prefix")?);
    let best = spring_config_constants(ctx)
        .into_iter()
        .map(|node| (canonical_config_key(&node.qualified_name), node))
        .filter(|(key, _)| key.starts_with(&prefix))
        .reduce(|a, b| if a.0.encode_utf16().count() <= b.0.encode_utf16().count() { a } else { b })?;
    Some(ResolvedRef::new(r, &best.1.id, 0.85, ResolvedBy::Framework))
}
