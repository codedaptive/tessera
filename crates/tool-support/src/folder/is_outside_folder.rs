//! `is_outside_folder`: whether a path argument lies outside a partial folder.

use std::path::Path;

use ::vcs::{git_output, GitEnvPolicy};

use super::is_partial_folder;

/// Whether `path`, a tool's path argument, lies outside the partial folder at `root`: it is not on disk under
/// `root`, the folder is partial, and git's index tracks it (`git --literal-pathspecs ls-files`, which lists sparse
/// entries and matches a directory prefix), so a typo or a path that exists nowhere is not called outside. In a
/// folder without `.git` (jj-only) nothing is called outside: no tracked-path list is readable there without a
/// version-control query tools does not have (a `Vcs` question such as whether the checked-out revision holds the
/// path, sync lane). The path is read the way users write it: `\` as `/`, an absolute path under `root` (as given or
/// canonicalized) made relative, then leading `./` and `/` dropped. An empty path is never outside. The checks run
/// cheapest first: a path present in the folder costs one stat; only a miss in a partial git folder costs one more
/// git process.
pub fn is_outside_folder(root: &Path, path: &str) -> bool {
    let forward = path.replace('\\', "/");
    let relative = relative_to(root, &forward);
    !relative.is_empty()
        && !root.join(relative).exists()
        && is_partial_folder(root)
        && root.join(".git").exists()
        && git_output(
            root,
            &["--literal-pathspecs", "ls-files", "--", relative],
            GitEnvPolicy::Lifecycle,
        )
        .is_some_and(|listed| !listed.is_empty())
}

fn relative_to<'a>(root: &Path, path: &'a str) -> &'a str {
    let as_path = Path::new(path);
    let mut rest = as_path
        .strip_prefix(root)
        .ok()
        .or_else(|| as_path.strip_prefix(root.canonicalize().ok()?).ok())
        .and_then(Path::to_str)
        .unwrap_or(path);
    while let Some(next) = rest.strip_prefix("./").or_else(|| rest.strip_prefix('/')) {
        rest = next;
    }
    rest
}
