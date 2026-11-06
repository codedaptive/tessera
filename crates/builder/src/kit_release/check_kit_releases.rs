//! `check_kit_releases`: a maintenance report over the build's Moot Kit repository record.

use super::{newer_release_tags, parse_kit_repos, KitRepo};
use ::repo_state::Git;
use ::repo_state::GitAnswer;

/// Checks each recorded repository in order with `git ls-remote --tags origin` from its checkout. Production's
/// `SystemGit` bounds each call to 5 seconds. All entries contribute a line, including failures, and any failure
/// makes the joined report an error; no entry prevents the next repository's check.
pub fn check_kit_releases(git: &dyn Git, repos: &str) -> Result<String, String> {
    let mut failed = false;
    let lines: Vec<String> = parse_kit_repos(repos)
        .into_iter()
        .map(|repo| match repo.and_then(|repo| check_repo(git, &repo)) {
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

fn check_repo(git: &dyn Git, repo: &KitRepo) -> Result<String, String> {
    match git.run(&repo.path, &["ls-remote", "--tags", "origin"]) {
        GitAnswer::Ok(output) => {
            let tags = newer_release_tags(&repo.release, &output).map_err(|error| format!("{}: {error}", repo.name))?;
            if tags.is_empty() {
                Ok(format!("{}: none newer than {}", repo.name, repo.release))
            } else {
                Ok(format!("{}: newer than {}: {}", repo.name, repo.release, tags.join(", ")))
            }
        }
        GitAnswer::Unavailable => Err(format!("{}: git unavailable", repo.name)),
        GitAnswer::Exit { status, stderr } => Err(format!(
            "{}: git exited {}: {}",
            repo.name,
            status.map_or_else(|| "signal".to_string(), |status| status.to_string()),
            stderr.lines().next().unwrap_or("")
        )),
    }
}
