//! `is_scope_file`: the files whose edit changes the index's scope.

/// True for a root-relative, `/`-separated path naming a file the index's scope is built from: `.git/info/exclude`,
/// the root `codegraph.json`, the root `.gitignore` and any nested `<dir>/.gitignore`. By name only: unlike
/// `EventFilter::classify`, a nested `.gitignore` under an ignored folder counts too, since a whole-tree reconcile it
/// triggers is always right, only slower.
pub fn is_scope_file(rel: &str) -> bool {
    matches!(rel, ".git/info/exclude" | "codegraph.json" | ".gitignore") || rel.ends_with("/.gitignore")
}
