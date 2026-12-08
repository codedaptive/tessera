//! `check_kit_releases_with`: a maintenance report over the build's Moot Kit repository record, asking for each
//! repository's published tags through the given function.

use std::path::Path;

use super::{newer_release_tags, parse_kit_repos, KitRepo};
use ::repo_state::VcsError;

/// Checks each recorded repository in order, asking `release_tags` for the tags its checkout's `origin` has. All
/// entries contribute a line, including failures, and any failure makes the joined report an error; no entry
/// prevents the next repository's check. A record with no entries is `Ok("no Kit repositories recorded")`.
pub fn check_kit_releases_with(
    release_tags: &dyn Fn(&Path) -> Result<String, VcsError>,
    repos: &str,
) -> Result<String, String> {
    let mut failed = false;
    let lines: Vec<String> = parse_kit_repos(repos)
        .into_iter()
        .map(|repo| match repo.and_then(|repo| check_repo(release_tags, &repo)) {
            Ok(line) => line,
            Err(error) => {
                failed = true;
                error
            }
        })
        .collect();
    if lines.is_empty() {
        return Ok("no Kit repositories recorded".to_string());
    }
    let report = lines.join("; ");
    if failed { Err(report) } else { Ok(report) }
}

fn check_repo(release_tags: &dyn Fn(&Path) -> Result<String, VcsError>, repo: &KitRepo) -> Result<String, String> {
    match release_tags(&repo.path) {
        Ok(output) => {
            let tags = newer_release_tags(&repo.release, &output).map_err(|error| format!("{}: {error}", repo.name))?;
            if tags.is_empty() {
                Ok(format!("{}: none newer than {}", repo.name, repo.release))
            } else {
                Ok(format!("{}: newer than {}: {}", repo.name, repo.release, tags.join(", ")))
            }
        }
        Err(VcsError::Unavailable) => Err(format!("{}: git unavailable", repo.name)),
        // vcs's message is "<status|signal>: <first stderr line>".
        Err(VcsError::Failed(message)) => Err(format!("{}: git exited {message}", repo.name)),
        Err(VcsError::NotAWorkingCopy) => Err(format!("{}: not a working copy", repo.name)),
        Err(VcsError::Stopped { .. }) => Err(format!("{}: git stopped before it answered", repo.name)),
    }
}
