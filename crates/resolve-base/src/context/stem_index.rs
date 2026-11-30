//! `stem_index`: indexed paths grouped by their lowered file stem, for the COBOL copybook lookup.

use std::collections::HashMap;

/// Each path keyed by its stem lowered with `to_lowercase` (Unicode, as a COPY member is matched), the paths of one
/// stem in input order. The returned paths are the input strings unchanged.
pub(crate) fn stem_index(files: &[String]) -> HashMap<String, Vec<String>> {
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for path in files {
        let key = stem(&path.replace('\\', "/")).to_lowercase();
        index.entry(key).or_default().push(path.clone());
    }
    index
}

/// The basename up to its last `.`, or the whole basename when it has none or starts with its only one (`.cpy`).
fn stem(path: &str) -> &str {
    let base = path.rsplit('/').next().unwrap_or(path);
    match base.rfind('.') {
        Some(dot) if dot > 0 => &base[..dot],
        _ => base,
    }
}
