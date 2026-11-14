//! `HitLines`: the text-mention hits of each name, held once per name.

use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Per searched name, the distinct lines that named it, by path; sorted, so evidence reads off in path then line
/// order.
pub(super) type HitLines = HashMap<String, BTreeMap<String, BTreeSet<u32>>>;
