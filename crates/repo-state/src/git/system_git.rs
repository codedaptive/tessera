//! `SystemGit`: the real `git` binary behind the `Git` seam.

/// Runs the `git` on `PATH`: `Git::run` is bounded to 5 seconds; `run_within` takes another bound. Variables that
/// would point git at another repository or inject one command's config are removed (`GitEnvPolicy::Lifecycle`,
/// the fork's `gitEnv`), with `LC_ALL=C` so its messages are in English. Unlike `crate::shared::git::git_output` it
/// keeps git's exit status and stderr, which tell "not a repository" from "git failed".
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemGit;
