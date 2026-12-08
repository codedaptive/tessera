//! `check_kit_releases`: the Moot Kit release report, asking origin for each repository's tags through `Vcs`.

use super::check_kit_releases_with;
use ::repo_state::Vcs;

/// `check_kit_releases_with` over `vcs.remote_refs(dir, "origin", ["refs/tags/*"])` from each checkout, keeping each
/// listed ref's name; `newer_release_tags` filters them client-side. The pattern carries the `*` because git matches
/// a pattern as `*/<pattern>`, so a bare `refs/tags/` lists nothing. `remote_refs` sets no time limit of its own:
/// the bound is whatever `vcs` sets, and the builder process passes a `GitVcs::under` with a 60 s deadline.
pub fn check_kit_releases(vcs: &dyn Vcs, repos: &str) -> Result<String, String> {
    check_kit_releases_with(
        &|dir| {
            Ok(vcs
                .remote_refs(dir, "origin", &["refs/tags/*".to_string()])?
                .into_iter()
                .map(|listed| listed.name)
                .collect())
        },
        repos,
    )
}
