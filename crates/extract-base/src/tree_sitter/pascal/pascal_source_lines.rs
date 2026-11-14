//! The Pascal source's lines (the fork's `this.pascalSourceLines ??= this.source.split(/\r?\n/)`,
//! tree-sitter.ts:9917, 9978).

use super::super::ExtractorContext;

impl ExtractorContext<'_> {
    /// The parsed source split at each `\n`, a `\r` before it dropped, made at the first ask and kept for the file.
    pub(crate) fn pascal_source_lines(&mut self) -> &[String] {
        let source = self.source;
        self.pascal.source_lines.get_or_insert_with(|| {
            source.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line).to_string()).collect()
        })
    }
}
