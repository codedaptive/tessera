//! Test-only: the segment vocabulary the store's node write fills, derived from catalog rows for the rank fixtures.

use std::collections::{BTreeMap, BTreeSet};

use name_segments::split_identifier_segments;
use ::shared::NodeKind;
use ::store::CatalogNode;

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
