//! `scope_digest`: the digest of the files that set a folder's scope (server spec rule 11, Scope files).

use std::fmt::Write;
use std::path::Path;

use ::repo_state::Vcs;
use ::source_files::{hash_content, PROJECT_CONFIG_FILENAME};

/// The lowercase hex SHA-256 (`hash_content`) of the scope files under `root`, in this order: `root`'s
/// `codegraph.json`, `root`'s `.gitignore`, then each file `vcs.ignore_rule_files(root)` names (the repository's
/// `info/exclude` and git's `core.excludesFile`), in its order. Each piece is framed as its role label, then the byte
/// length of its content (read as bytes, decoded lossily) and the content, so no two lists of contents give the same text. A file's
/// path is never hashed: a linked worktree's `info/exclude` sits at another path from its main checkout's and sets the
/// same scope. A missing or unreadable file is the marker `absent` under its label; when version control cannot name
/// its rule files the whole list is the marker `unknown`. Nested `.gitignore` files are left out: version control
/// reports their changes as paths (rule 11).
pub(crate) fn scope_digest(vcs: &dyn Vcs, root: &Path) -> String {
    let mut framed = String::new();
    frame(&mut framed, "codegraph.json", &root.join(PROJECT_CONFIG_FILENAME));
    frame(&mut framed, ".gitignore", &root.join(".gitignore"));
    match vcs.ignore_rule_files(root) {
        Ok(rules) => rules.iter().for_each(|rule| frame(&mut framed, "rule", rule)),
        Err(_) => framed.push_str("rules\0unknown\0"),
    }
    hash_content(&framed)
}

/// Appends `label`, then the byte length of `path`'s lossily decoded content and the content, or the `absent` marker.
fn frame(framed: &mut String, label: &str, path: &Path) {
    match std::fs::read(path) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            let _ = write!(framed, "{label}\0{}\0{text}", text.len());
        }
        Err(_) => {
            let _ = write!(framed, "{label}\0absent\0");
        }
    }
}
