//! Sensitive-root checks with an explicit home for isolated callers.

use std::fs;
use std::path::Path;

use super::fold_path_case::fold_path_case;
use super::is_same_or_under::is_same_or_under;
use super::resolved_path::resolved_path;
use super::sensitive_home_trees::sensitive_home_trees;
use super::sensitive_paths::SENSITIVE_PATHS;
use super::sensitive_system_paths::sensitive_system_paths;

/// Fork src/utils.ts:369-399 checks all system candidates before checking any home tree.
pub fn sensitive_directory_refusal_with_home(dir_path: &Path, home: Option<&Path>) -> Option<String> {
    let lexical = resolved_path(dir_path);
    let resolved = lexical.to_string_lossy().into_owned();
    // Fork src/utils.ts:263-269 strips Win32 namespaces. Tessera does not build for Windows,
    // so lexical and resolved are identical here; there is no namespace-prefix transformation.
    let mut candidates = vec![resolved.clone()];
    // Fork src/utils.ts:277-282,372-374: failed realpath leaves the lexical check intact.
    if let Ok(real) = fs::canonicalize(&lexical) {
        let real = real.to_string_lossy().into_owned();
        if real != resolved {
            candidates.push(real);
        }
    }
    // Fork src/utils.ts:375-376 keeps the requested spelling and names a differing real target.
    let named = |candidate: &str| {
        if candidate == resolved {
            resolved.clone()
        } else {
            format!("{resolved} (resolves to {candidate})")
        }
    };
    let system_paths = sensitive_system_paths();
    for candidate in &candidates {
        // Fork src/utils.ts:381-386 lowercases the literal system-set check on every platform.
        if SENSITIVE_PATHS.contains(&candidate.as_str())
            || SENSITIVE_PATHS.contains(&candidate.to_lowercase().as_str())
            || system_paths.contains(&fold_path_case(candidate))
        {
            return Some(format!(
                "Refusing to operate on sensitive system directory: {}",
                named(candidate)
            ));
        }
    }
    let home_trees = sensitive_home_trees(home);
    for candidate in &candidates {
        // Fork src/utils.ts:390-395 refuses home trees recursively, including missing descendants.
        let folded = fold_path_case(candidate);
        if home_trees.iter().any(|tree| is_same_or_under(&folded, tree)) {
            return Some(format!(
                "Refusing to operate on sensitive directory: {}",
                named(candidate)
            ));
        }
    }
    None
}
