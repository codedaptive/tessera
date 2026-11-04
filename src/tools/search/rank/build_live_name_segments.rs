//! Live segment proposals derive from the same revision-aware catalog as exact and fuzzy search.

use std::collections::{BTreeMap, BTreeSet};

use crate::shared::NodeKind;
use crate::store::CatalogNode;
use crate::tools::search::segments::split_identifier_segments;

pub(super) fn build_live_name_segments(rows: &[CatalogNode]) -> BTreeMap<String, Vec<String>> {
    let names = rows
        .iter()
        .filter(|r| !matches!(r.kind, NodeKind::File | NodeKind::Import))
        .map(|r| r.name.as_str())
        .collect::<BTreeSet<_>>();
    let mut segments: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for name in names {
        for segment in split_identifier_segments(name) {
            segments.entry(segment).or_default().push(name.into());
        }
    }
    segments
}
