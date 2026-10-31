//! `gitdir_target`: where a `.git` pointer file points.

/// The trimmed target of the first `gitdir:` line in a `.git` pointer file's text (the fork's `^gitdir:\s*(.+)$`),
/// `None` when there is none or it is empty.
pub(in crate::extract::discover) fn gitdir_target(text: &str) -> Option<&str> {
    let target = text.lines().find_map(|line| line.strip_prefix("gitdir:"))?.trim();
    (!target.is_empty()).then_some(target)
}
