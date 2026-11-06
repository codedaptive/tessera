//! `apply_aliases`: rewrite an import path through an alias map.

use super::alias_map::AliasMap;
use crate::paths::escapes_root;
use crate::paths::join_path;

/// The candidate project-relative paths for `import_path`, in tsconfig priority order, from the most specific pattern
/// it matches; `[]` when none matches. A rewrite that escapes the project is skipped. The caller still tries each
/// candidate with the language's extensions.
pub fn apply_aliases(import_path: &str, aliases: &AliasMap) -> Vec<String> {
    for pat in &aliases.patterns {
        if !import_path.starts_with(&pat.prefix)
            || (!pat.suffix.is_empty() && !import_path.ends_with(&pat.suffix))
        {
            continue;
        }
        let captured = if pat.has_wildcard {
            // The prefix and the suffix may not share characters: `@x/*/index` against `@x/index` leaves nothing for
            // `*` to stand on, so tsc skips the pattern and a less specific one may still match.
            if import_path.len() < pat.prefix.len() + pat.suffix.len() {
                continue;
            }
            &import_path[pat.prefix.len()..import_path.len() - pat.suffix.len()]
        } else if import_path != pat.prefix {
            continue;
        } else {
            ""
        };
        return pat
            .replacements
            .iter()
            .map(|target| {
                if pat.has_wildcard {
                    target.replacen('*', captured, 1)
                } else {
                    target.clone()
                }
            })
            .map(|filled| join_path(&aliases.base_url, &filled))
            .filter(|path| !escapes_root(path))
            .collect();
    }
    Vec::new()
}
