//! `alias_and_base_url_candidates`: where a non-relative specifier can live under an alias map.

use super::alias_map::AliasMap;
use super::apply_aliases::apply_aliases;
use crate::paths::escapes_root;
use crate::paths::join_path;

/// The targets of the most specific matching pattern, then the specifier read from `base_url` when the config declares
/// one, in the order tsc tries them. A candidate that escapes the project, or is the root itself, is dropped.
pub fn alias_and_base_url_candidates(import_path: &str, aliases: &AliasMap) -> Vec<String> {
    let mut out = apply_aliases(import_path, aliases);
    if aliases.declares_base_url {
        let path = join_path(&aliases.base_url, import_path);
        if !path.is_empty() && !escapes_root(&path) {
            out.push(path);
        }
    }
    out
}
