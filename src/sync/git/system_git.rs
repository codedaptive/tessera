//! `SystemGit`: the real `git` binary behind the `Git` seam.

/// Runs the `git` on `PATH` (see its `Git` impl): bounded to 5 seconds, with the variables that would point git at
/// another repository or inject one command's config removed (`GitEnvPolicy::Lifecycle`, the fork's `gitEnv`), and
/// `LC_ALL=C` so its messages are in English. Unlike `crate::server::git::git_output` it keeps git's exit status and
/// stderr, which tell "not a repository" from "git failed".
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemGit;
