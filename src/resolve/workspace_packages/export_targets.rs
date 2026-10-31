//! `export_targets`: the targets an `exports` value names, best first.

use crate::resolve::jsonc::OrderedJson;

/// Conditions an `exports` target is read through first: the ones TypeScript and the bundlers resolve by.
const RESOLVING: [&str; 6] = [
    "import",
    "require",
    "node",
    "module",
    "module-sync",
    "default",
];
/// `types`/`typings` come last: a declaration file is the package as tsc reads it, the implementation is what its
/// importers run. Any other condition (`browser`, a custom `@acme/source`) is in between.
const TYPES: [&str; 2] = ["types", "typings"];

fn tier(condition: &str) -> usize {
    if RESOLVING.contains(&condition) {
        0
    } else if TYPES.contains(&condition) {
        2
    } else {
        1
    }
}

/// A string is one target; an array is its items' targets in order; an object's conditions are read by tier (resolving
/// conditions, other conditions, types), by key order within each tier, each one nested. Anything else names none.
pub(super) fn export_targets(value: &OrderedJson) -> Vec<String> {
    match value {
        OrderedJson::String(target) => vec![target.clone()],
        OrderedJson::Array(items) => items.iter().flat_map(export_targets).collect(),
        OrderedJson::Object(conditions) => (0..3)
            .flat_map(|t| conditions.iter().filter(move |(key, _)| tier(key) == t))
            .flat_map(|(_, v)| export_targets(v))
            .collect(),
        _ => Vec::new(),
    }
}
