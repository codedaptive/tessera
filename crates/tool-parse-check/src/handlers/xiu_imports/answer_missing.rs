//! `answer_missing`: C2's answer for a path inside the project root that is not on disk (server spec rule 63).
//!
//! It opens the index, so it has no unit test: the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs (`zit_xiu_imports_deleted_*` and
//! `zit_xiu_imports_never_existing_*`) prove it.

use super::imports_json;
use crate::handlers::xiu_module_path::{in_one_state, unsupported};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::Language;
use ::source_files::detect_language;
use ::tool_support::handlers::xiu::{catch_up, indexes_path, NOT_INDEXED};
use ::tool_support::project::IndexedProject;

/// Answers `rel`, an index key inside the root with no bytes on disk, with a null hash and no imports. A path Tessera
/// does not index (`indexes_path`) answers `not_indexed`, never stale (rule 35). A path whose language, from its name,
/// is other than Rust or Python answers `unsupported` (rule 57). Otherwise the file is stale while the index still
/// holds a record for it: when it does and `fresh_sync` is lent, the root is caught up once and the record looked up
/// again. `is_stale` is not asked: with no bytes on disk there is nothing to hash, so the held record decides.
pub(super) fn answer_missing(project: &IndexedProject, rel: &str, fresh_sync: Option<&dyn FreshSync>) -> ToolResult {
    let root = project.root();
    if !indexes_path(root, rel) {
        return in_one_state(project, imports_json(rel, None, false, Some(NOT_INDEXED), &[]));
    }
    let language = detect_language(rel, None, None, Some(root));
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported(project, language.as_str());
    }
    let held = || project.graph().store().file_by_path(rel).ok().flatten().is_some();
    let mut stale = held();
    if let (true, Some(fresh_sync)) = (stale, fresh_sync) {
        catch_up(project, fresh_sync);
        stale = held();
    }
    in_one_state(project, imports_json(rel, None, stale, None, &[]))
}
