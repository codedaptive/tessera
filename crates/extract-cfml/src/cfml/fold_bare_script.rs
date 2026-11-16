//! The result half of the fork's `extractBareScript` (cfml-extractor.ts).

use super::CfmlExtractor;
use ::shared::{ExtractionResult, NodeKind};

/// The name the walker gives a declaration with no name.
const ANONYMOUS: &str = "<anonymous>";

impl CfmlExtractor<'_> {
    /// Takes `result`, a bare-script file's cfscript extraction, stamping every node and reference with the file's
    /// language. cfscript's `component`/`interface` has no name (a CFC's component name is implicit from its file
    /// name), so the walker names it `<anonymous>`: it is renamed after the file and qualified `<path>::<name>`, and
    /// members scoped under it (`<anonymous>::save`) carry the rename (`UserService::save`), so type-validated method
    /// resolution can match them. Inner anonymous segments are left alone.
    pub(super) fn fold_bare_script(&mut self, result: ExtractionResult) {
        let component_name = self.component_name_from_path();
        for mut node in result.nodes {
            node.language = self.language;
            if node.name == ANONYMOUS && matches!(node.kind, NodeKind::Class | NodeKind::Interface) {
                node.name.clone_from(&component_name);
                node.qualified_name = format!("{}::{component_name}", self.file_path);
            } else if node.qualified_name == ANONYMOUS || node.qualified_name.starts_with("<anonymous>::") {
                node.qualified_name = format!("{component_name}{}", &node.qualified_name[ANONYMOUS.len()..]);
            }
            self.result.nodes.push(node);
        }
        self.result.edges.extend(result.edges);
        for mut reference in result.unresolved_references {
            reference.language = Some(self.language);
            self.result.unresolved_references.push(reference);
        }
        self.result.errors.extend(result.errors);
    }
}
