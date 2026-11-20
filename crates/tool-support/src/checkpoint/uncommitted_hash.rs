//! `uncommitted_hash`: the content hash of the uncommitted changes (fork 4fdda779 checkpoint.ts:196-230).

use ::source_files::hash_content;
use ::vcs::PathContent;

/// The blob of a path whose working-tree file is gone: git's null object id, which no real blob hashes to, so a
/// deletion never collides with content (fork :55-59, DELETED_BLOB).
const DELETED_BLOB: &str = "0000000000000000000000000000000000000000";

/// sha256 hex over `{path}\0{blob}\n` for each entry, sorted by path. Paths compare by UTF-16 code units, as the
/// fork's JavaScript `<` does (:220), so the order matches the fork's for every UTF-8 name. The blob is the content id,
/// forty zeros for a missing path, and `submodule` for a folder (a changed nested repository, :209-211).
pub(crate) fn uncommitted_hash(entries: &[(String, PathContent)]) -> String {
    let mut sorted: Vec<&(String, PathContent)> = entries.iter().collect();
    sorted.sort_by(|(a, _), (b, _)| a.encode_utf16().cmp(b.encode_utf16()));
    let input: String = sorted
        .into_iter()
        .map(|(path, content)| format!("{path}\0{}\n", blob(content)))
        .collect();
    hash_content(&input)
}

fn blob(content: &PathContent) -> &str {
    match content {
        PathContent::Id(id) => id,
        PathContent::Missing => DELETED_BLOB,
        PathContent::Folder => "submodule",
    }
}
