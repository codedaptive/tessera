//! `exported_targets`: the `exports` targets for a subpath key.

/// `exports`' targets for `key` (`.` or `./utils`): the exact key's, else the single-`*` pattern with the longest
/// prefix, its `*` filled in with what the key has there. A key shorter than a pattern's prefix and suffix together
/// never matches; of equal prefixes the first declared wins.
pub(super) fn exported_targets(exports: &[(String, Vec<String>)], key: &str) -> Vec<String> {
    if let Some((_, exact)) = exports.iter().find(|(k, _)| k == key) {
        return exact.clone();
    }
    let mut best: Option<(usize, &str, &Vec<String>)> = None;
    for (pattern, targets) in exports {
        let Some((prefix, suffix)) = pattern.split_once('*') else {
            continue;
        };
        if suffix.contains('*') || key.len() < prefix.len() + suffix.len() {
            continue;
        }
        if !key.starts_with(prefix)
            || !key.ends_with(suffix)
            || best.is_some_and(|(len, ..)| prefix.len() <= len)
        {
            continue;
        }
        best = Some((
            prefix.len(),
            &key[prefix.len()..key.len() - suffix.len()],
            targets,
        ));
    }
    best.map_or_else(Vec::new, |(_, matched, targets)| {
        targets.iter().map(|t| t.replace('*', matched)).collect()
    })
}
