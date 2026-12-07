//! `scope_digest`: the digest of the files that set a folder's scope (server spec rule 11, Scope files).

use std::fmt::Write;
use std::path::{Path, PathBuf};

use ::repo_state::{git_common_dir, Vcs};
use ::source_files::{hash_content, PROJECT_CONFIG_FILENAME};

/// The lowercase hex SHA-256 (`hash_content`) of the scope files under `root`, in this order: `root`'s
/// `codegraph.json`, `root`'s `.gitignore`, then each file `vcs.ignore_rule_files(root)` names (the worktree's own
/// `info/exclude`, the per-worktree file the scan reads, and git's `core.excludesFile`), in its order, then, in a
/// linked worktree, the common dir's `info/exclude` (`git_common_dir`), which git's untracked listing applies, framed
/// only when its bytes differ from the worktree's own `info/exclude` (absent differs from present), so a worktree whose
/// own file matches its main checkout's has the main checkout's digest; a plain repository names that file once among
/// the rule files, so it is not framed twice. Each piece is framed as its role
/// label, then the byte length of its content and the content when the bytes are valid UTF-8, else `hex` and the
/// lowercase hex of the bytes (`hex` is never a length, so no two lists of contents give the same text). A file's
/// path is never hashed: a linked worktree's `info/exclude` sits at another path from its main checkout's and sets the
/// same scope. A missing or unreadable file is the marker `absent` under its label; when version control cannot name
/// its rule files the whole list is the marker `unknown`. Nested `.gitignore` files are left out: version control
/// reports their changes as paths (rule 11).
pub(crate) fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    let mut framed = String::new();
    frame(&mut framed, "codegraph.json", &root.join(PROJECT_CONFIG_FILENAME));
    frame(&mut framed, ".gitignore", &root.join(".gitignore"));
    match vcs.ignore_rule_files(root) {
        Ok(rules) => {
            rules.iter().for_each(|rule| frame(&mut framed, "rule", rule));
            let own = rules.iter().find(|rule| rule.ends_with("info/exclude")).and_then(|own| std::fs::read(own).ok());
            let common = git_common_dir(vcs, root).map(|common| common.join("info").join("exclude"));
            if let Some(common) = common.filter(|common| {
                !rules.iter().any(|rule| same_file(rule, common)) && std::fs::read(common).ok() != own
            }) {
                frame(&mut framed, "common-exclude", &common);
            }
        }
        Err(_) => framed.push_str("rules\0unknown\0"),
    }
    hash_content(&framed)
}

/// Appends `label`, then the byte length and the text of `path`'s content when it is valid UTF-8, else `hex` and its
/// lowercase hex; or the `absent` marker.
fn frame(framed: &mut String, label: &str, path: &Path) {
    let _ = match std::fs::read(path) {
        Ok(bytes) => match std::str::from_utf8(&bytes) {
            Ok(text) => write!(framed, "{label}\0{}\0{text}", text.len()),
            Err(_) => {
                let _ = write!(framed, "{label}\0hex\0");
                bytes.iter().try_for_each(|byte| write!(framed, "{byte:02x}"))
            }
        },
        Err(_) => write!(framed, "{label}\0absent\0"),
    };
}

/// Whether `a` and `b` name one file: their nearest existing ancestors canonicalized, with the rest of each path
/// rejoined, so a missing file or folder still compares by where it would be; the plain paths when neither resolves.
fn same_file(a: &Path, b: &Path) -> bool {
    match (resolved(a), resolved(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

/// `path` with its nearest existing ancestor canonicalized and the missing components after it appended.
fn resolved(path: &Path) -> Option<PathBuf> {
    let mut missing = Vec::new();
    let mut existing = path;
    loop {
        if let Ok(canonical) = existing.canonicalize() {
            return Some(missing.iter().rev().fold(canonical, |dir, name| dir.join(name)));
        }
        missing.push(existing.file_name()?);
        existing = existing.parent()?;
    }
}
