//! The fork's `componentNameFromPath` (cfml-extractor.ts).

use super::CfmlExtractor;

impl CfmlExtractor<'_> {
    /// The file name (after the last `/` or `\`; the whole path when that is empty) without a `.cfc`, `.cfm` or
    /// `.cfs` extension in any case: a CFC's component name is implicit from its file name.
    pub(super) fn component_name_from_path(&self) -> String {
        let file_name = self.file_path.rsplit(['/', '\\']).next().filter(|s| !s.is_empty()).unwrap_or(self.file_path);
        let stem_len = file_name.len().saturating_sub(4);
        match file_name.get(stem_len..) {
            Some(ext) if [".cfc", ".cfm", ".cfs"].iter().any(|e| ext.eq_ignore_ascii_case(e)) => file_name[..stem_len].to_string(),
            _ => file_name.to_string(),
        }
    }
}
