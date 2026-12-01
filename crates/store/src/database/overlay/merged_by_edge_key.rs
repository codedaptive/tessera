//! `merged_by_edge_key`: the rule that merges one read's edge rows across a base and its overlay.

use std::collections::HashSet;

use ::shared::Edge;

use super::shadowed_reads::ShadowedReads;
use crate::database::keys::EdgeKey;

/// The `base` rows whose edge (`edge` of the row) `shadow` does not hide, then the `overlay` rows whose edge's key is
/// not among them: the edges table keeps the first row of a key (`insert_edges`), so an edge both layers hold answers
/// once, as the base's. `base` and `overlay` must be the same read of each layer, so a shared key is in both answers.
/// Each layer's order is kept. `merged_edges` and `merged_edges_with_ids` are this rule over their row shapes.
pub(in crate::database) fn merged_by_edge_key<T>(
    shadow: &ShadowedReads,
    base: Vec<T>,
    overlay: Vec<T>,
    edge: impl Fn(&T) -> &Edge,
) -> Vec<T> {
    let mut rows: Vec<T> = base.into_iter().filter(|row| !shadow.hides_edge(edge(row))).collect();
    let visible: HashSet<EdgeKey> = rows.iter().map(|row| EdgeKey::from(edge(row))).collect();
    rows.extend(overlay.into_iter().filter(|row| !visible.contains(&EdgeKey::from(edge(row)))));
    rows
}
