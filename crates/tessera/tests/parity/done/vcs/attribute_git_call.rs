//! Traces a git call to the code that asks it, by its arguments.
use super::Attribution;

/// The argument starts of crates/vcs's two calls: tool-support's is_outside_folder.rs:25 and
/// git_sparse_checkout.rs:25, both through crates/vcs/src/git_run_with_input.rs:42.
const CRATES_VCS_CALLS: [&[&str]; 2] =
    [&["--literal-pathspecs", "ls-files"], &["config", "--bool", "core.sparseCheckout"]];

/// The git subcommands ccvcslib v0.2.1 runs (every git_run, git_run_unlimited and git_run_with_input call in its src/).
const CCVCSLIB_SUBCOMMANDS: [&str; 20] = [
    "rev-parse", "ls-files", "ls-tree", "ls-remote", "status", "diff", "show", "cat-file", "hash-object", "config",
    "check-ignore", "worktree", "rev-list", "merge-base", "update-index", "init", "add", "commit", "clone", "checkout",
];

/// CratesVcs when `args` start as one of crates/vcs's calls; else Ccvcslib with the subcommand when it is one
/// ccvcslib runs; else Unattributed. The subcommand is the first argument after the global options ccvcslib passes:
/// each `-c <value>` pair and `--literal-pathspecs` (its git_track_paths_with_kinds.rs:47-51 runs
/// `-c core.autocrlf=false --literal-pathspecs add`).
pub fn attribute_git_call(args: &[String]) -> Attribution {
    if CRATES_VCS_CALLS.iter().any(|start| args.len() >= start.len() && start.iter().zip(args).all(|(s, a)| *s == a.as_str())) {
        return Attribution::CratesVcs;
    }
    let mut rest = args.iter().map(String::as_str);
    let subcommand = loop {
        match rest.next() {
            Some("-c") => {
                rest.next();
            }
            Some("--literal-pathspecs") => {}
            other => break other,
        }
    };
    match subcommand {
        Some(name) if CCVCSLIB_SUBCOMMANDS.contains(&name) => Attribution::Ccvcslib(name.to_string()),
        _ => Attribution::Unattributed,
    }
}
