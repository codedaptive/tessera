//! `JsxFile::mappings`: the file's imports (4fdda779 callback-synthesizer.ts:2089, 2101, 2207).

use ::resolve_base::types::ImportMapping;

use crate::synthesis::react_component::import_mappings_of;

use super::jsx_file::JsxFile;
use super::language_for_jsx_file::language_for_jsx_file;

impl JsxFile<'_> {
    /// The file's import mappings, read once as its extension's language (`language_for_jsx_file`).
    pub(super) fn mappings(&self) -> &[ImportMapping] {
        self.mappings
            .get_or_init(|| import_mappings_of(self.file, language_for_jsx_file(self.file), self.ctx))
    }
}
