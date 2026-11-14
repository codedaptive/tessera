//! `JsxFile`: one file's lookups for the jsx-render pass, read once each (4fdda779 callback-synthesizer.ts:2590-2622,
//! 2698-2701).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;
use ::resolve_base::types::ImportMapping;
use ::shared::{Language, Node};

use crate::synthesis::react_component::DeclaredComponent;

/// The component each (module, export) renders, for the whole pass (the fork's `exports`).
pub(super) type ExportMemo = RefCell<HashMap<(String, String), Option<Node>>>;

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

/// One `importsOf` of the fork: the local name → imported file map it fills on first use, read as `language`.
#[derive(Clone, Copy)]
pub(super) struct ImportsOf<'c> {
    pub(super) cell: &'c OnceCell<HashMap<String, String>>,
    pub(super) language: Language,
}

/// A file's lookups, nothing read yet.
pub(super) fn jsx_file<'a>(
    ctx: &'a dyn ResolutionContext,
    cfg: &'a ProjectConfig,
    file: &'a str,
    exports: &'a ExportMemo,
) -> JsxFile<'a> {
    JsxFile {
        ctx,
        cfg,
        file,
        exports,
        mappings: OnceCell::new(),
        own_values: RefCell::new(HashMap::new()),
    }
}
