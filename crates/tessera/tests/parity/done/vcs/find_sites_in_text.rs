//! Finds the lines of one source file that may ask version control a question.
use super::{Site, SiteKind};

/// The chars that bound a `.git` path token on each side: a quote or a path separator.
const DOT_GIT_BOUNDS: [u8; 3] = [b'"', b'/', b'\\'];

/// The sites in `text`, the contents of the file at repo-relative `path`, one per (line, kind), in line order.
/// Lines whose trimmed start is `//` are comments and are skipped. Spawn: `Command::new("git")`. Git2: `git2::`, or
/// in a Cargo.toml a line starting `git2` then ` `, `=` or `.`; Gix the same for `gix`. DotGit: `.git` with a quote or
/// path separator on both sides, so `".git"`, `".git/HEAD"` and `"x/.git/y"` match, and `.gitignore`, `foo.git` and
/// backticked prose do not. A site's text is its line trimmed.
pub fn find_sites_in_text(path: &str, text: &str) -> Vec<Site> {
    let manifest = path.ends_with("Cargo.toml");
    let mut sites = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with("//") {
            continue;
        }
        let kinds = [
            (SiteKind::Spawn, line.contains("Command::new(\"git\")")),
            (SiteKind::Git2, uses_library(line, "git2", manifest)),
            (SiteKind::Gix, uses_library(line, "gix", manifest)),
            (SiteKind::DotGit, has_dot_git(line)),
        ];
        for (kind, found) in kinds {
            if found {
                sites.push(Site { path: path.to_string(), line: index + 1, text: line.to_string(), kind });
            }
        }
    }
    sites
}

/// `<name>::` anywhere, or in a manifest a dependency line `<name>` followed by ` `, `=` or `.`.
fn uses_library(line: &str, name: &str, manifest: bool) -> bool {
    line.contains(&format!("{name}::"))
        || (manifest && line.strip_prefix(name).is_some_and(|rest| rest.starts_with([' ', '=', '.'])))
}

fn has_dot_git(line: &str) -> bool {
    let bytes = line.as_bytes();
    line.match_indices(".git").any(|(at, _)| {
        let before = at.checked_sub(1).map(|i| bytes[i]);
        let after = bytes.get(at + 4).copied();
        before.is_some_and(|b| DOT_GIT_BOUNDS.contains(&b)) && after.is_some_and(|b| DOT_GIT_BOUNDS.contains(&b))
    })
}
