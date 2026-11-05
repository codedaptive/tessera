//! `newer_release_tags`: numeric release comparison over `git ls-remote --tags` output.

use std::collections::BTreeSet;

/// Keeps only `v<major>.<minor>.<patch>` tags strictly newer than `release`, sorted numerically and deduplicated.
/// Peeled annotated tags denote the same release. Pre-release, build and non-release tags are ignored; an invalid
/// current release is an error because the build's `unknown` value cannot establish which tags are newer.
pub fn newer_release_tags(release: &str, ls_remote: &str) -> Result<Vec<String>, String> {
    let current = version(release).ok_or_else(|| format!("invalid Kit release: {release}"))?;
    Ok(ls_remote
        .lines()
        .filter_map(|line| line.split_once('\t')?.1.strip_prefix("refs/tags/"))
        .filter_map(|tag| version(tag.strip_suffix("^{}").unwrap_or(tag)))
        .filter(|tag| *tag > current)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|(major, minor, patch)| format!("v{major}.{minor}.{patch}"))
        .collect())
}

fn version(tag: &str) -> Option<(u64, u64, u64)> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut number = || {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) || (part.len() > 1 && part.starts_with('0')) {
            return None;
        }
        part.parse().ok()
    };
    let parsed = (number()?, number()?, number()?);
    parts.next().is_none().then_some(parsed)
}
