//! `newer_release_tags`: published `v<semver>` tags ordered by SemVer precedence, then tag bytes.

use semver::Version;

/// Keeps the `refs/tags/v<semver>` names in `ref_names` strictly newer than `release` by SemVer precedence,
/// preserving the tag's text; names outside `refs/tags/` are ignored. Sorts by precedence, then tag bytes; distinct
/// build metadata stays because SemVer ignores it for precedence, so neither tag supersedes the other. Prereleases
/// follow SemVer ordering. Invalid remote tags are ignored; an invalid current release is an error because it cannot
/// establish precedence.
pub fn newer_release_tags(release: &str, ref_names: &[String]) -> Result<Vec<String>, String> {
    let current = version(release).ok_or_else(|| format!("invalid Kit release: {release}"))?;
    let mut tags: Vec<_> = ref_names
        .iter()
        .filter_map(|name| name.strip_prefix("refs/tags/"))
        .filter_map(|tag| version(tag).map(|version| (version, tag)))
        .filter(|(version, _)| version.cmp_precedence(&current).is_gt())
        .collect();
    tags.sort_by(|(left, left_tag), (right, right_tag)| {
        left.cmp_precedence(right).then_with(|| left_tag.cmp(right_tag))
    });
    Ok(tags.into_iter().map(|(_, tag)| tag.to_string()).collect())
}

fn version(tag: &str) -> Option<Version> {
    Version::parse(tag.strip_prefix('v')?).ok()
}
