//! `JsxFile`: one file's lookups for the jsx-render pass, read once each (4fdda779 callback-synthesizer.ts:2590-2622,
//! 2698-2701).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::types::ImportMapping;

use crate::synthesis::react_component::DeclaredComponent;

use super::export_memo::ExportMemo;

/// The file being read and what the pass shares with it: the context, the run's one `ProjectConfig` and the
/// export memo. The file's import mappings and its own values under each name are read on first use.
pub(super) struct JsxFile<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) cfg: &'a ProjectConfig,
    pub(super) file: &'a str,
    pub(super) exports: &'a ExportMemo,
    pub(super) mappings: OnceCell<Vec<ImportMapping>>,
    pub(super) own_values: RefCell<HashMap<String, Option<DeclaredComponent>>>,
}
