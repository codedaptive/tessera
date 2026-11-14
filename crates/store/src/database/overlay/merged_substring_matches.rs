//! `merged_substring_matches`: `nodes_by_name_substring` across a base and its overlay.

use super::overlay_base::OverlayBase;
use super::shadowed_reads::ShadowedReads;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::explore::{NameSubstringMatch, NameSubstringOptions};

/// `nodes_by_name_substring` over the stack: shorter names first, equal lengths base rows first, each layer's rows in
/// its own order, cut to `options.limit` (negative: no limit). The base is asked for the limit plus every base node
/// row the overlay hides, so it still holds the first rows it can show.
pub(in crate::database) fn merged_substring_matches(
    shadow: &ShadowedReads,
    base: &dyn OverlayBase,
    overlay: &Store,
    substring: &str,
    options: &NameSubstringOptions,
) -> Result<Vec<NameSubstringMatch>, StoreError> {
    let hidden = i64::try_from(shadow.nodes().len() + shadow.replaced().len()).unwrap_or(i64::MAX);
    let base_options = NameSubstringOptions {
        limit: if options.limit < 0 { options.limit } else { options.limit.saturating_add(hidden) },
        ..options.clone()
    };
    let mut matches: Vec<NameSubstringMatch> = base
        .nodes_by_name_substring(substring, &base_options)?
        .into_iter()
        .filter(|hit| !shadow.hides_node_row(&hit.node.id))
        .collect();
    matches.extend(overlay.nodes_by_name_substring(substring, options)?);
    matches.sort_by_key(|hit| sqlite_length(&hit.node.name));
    if let Ok(limit) = usize::try_from(options.limit) {
        matches.truncate(limit);
    }
    Ok(matches)
}

/// SQLite's `length` of a text: Unicode scalars up to the first NUL, the length `Store::nodes_by_name_substring`
/// orders by.
fn sqlite_length(name: &str) -> usize {
    name.chars().take_while(|c| *c != '\0').count()
}
