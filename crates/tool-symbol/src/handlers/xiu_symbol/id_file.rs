//! `id_file`: the file a symbol id names, when A1's `symbol` argument is one.

use super::root_relative;
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::tool_support::handlers::xiu::SymbolId;
use ::tool_support::project::IndexedProject;
use std::path::PathBuf;

/// `query` read as an id and the real path of the file it names. An id's file part is the index's own key, the
/// repo-relative `/`-separated path, since ids come back unchanged (server spec rule 34). So it is an id when it
/// parses as `<path>::<qualified name>` and either the index has a record for exactly that path (the path is None
/// when that file is gone from disk), or the path is a file on disk inside the root written in that same form, so a
/// file written after the last sync still names a file to catch up or to call not indexed (rules 35, 36). Anything
/// else reads as a name: `./src/a.rs::alpha`, an absolute path, or a qualified name such as `Widget::work`.
pub fn id_file(project: &IndexedProject, query: &str) -> Option<(SymbolId, Option<PathBuf>)> {
    let id = SymbolId::parse(query)?;
    let root = project.root();
    let path = path_within_root(root, &id.file);
    if matches!(project.graph().store().file_by_path(&id.file), Ok(Some(_))) {
        return Some((id, path));
    }
    let path = path?;
    (root_relative(root, &path).as_deref() == Some(id.file.as_str())).then_some((id, Some(path)))
}
