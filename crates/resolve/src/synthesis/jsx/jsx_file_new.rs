//! `JsxFile::new` (4fdda779 callback-synthesizer.ts:2616-2622).

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::project_config::ProjectConfig;

use super::export_memo::ExportMemo;
use super::jsx_file::JsxFile;

impl<'a> JsxFile<'a> {
    /// A file's lookups, nothing read yet.
    pub(super) fn new(
        ctx: &'a dyn ResolutionContext,
        cfg: &'a ProjectConfig,
        file: &'a str,
        exports: &'a ExportMemo,
    ) -> Self {
        JsxFile {
            ctx,
            cfg,
            file,
            exports,
            mappings: OnceCell::new(),
            own_values: RefCell::new(HashMap::new()),
        }
    }
}
