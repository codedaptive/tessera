//! The names a Pascal routine or anonymous method declares before its body (tree-sitter.ts:9367-9392).

use super::super::ExtractorContext;
use super::pascal_named_child;
use ::tree_sitter::Node;
use std::collections::HashMap;

impl ExtractorContext<'_> {
    /// The names a routine (a `defProc`) or an anonymous method (a `lambda`) declares, lowercased, each with the class
    /// or record type it is declared with: `result`, the parameters, and (without `header_only`) its `var` and
    /// `const` sections. A nested routine's name is not among them: it is a routine to call.
    pub(crate) fn pascal_routine_locals(&self, routine: Node, header_only: bool) -> HashMap<String, Option<String>> {
        let header = if routine.kind() == "lambda" { Some(routine) } else { pascal_named_child(routine, "declProc") };
        let mut names = HashMap::new();
        names.insert("result".to_string(), self.pascal_type_name(header.and_then(|h| pascal_named_child(h, "typeref"))));
        if let Some(args) = header.and_then(|h| pascal_named_child(h, "declArgs")) {
            let mut cursor = args.walk();
            for arg in args.named_children(&mut cursor).filter(|arg| arg.kind() == "declArg") {
                self.declare_pascal_local(&mut names, arg);
            }
        }
        if header_only {
            return names;
        }
        let mut cursor = routine.walk();
        for section in routine.named_children(&mut cursor) {
            if matches!(section.kind(), "declVars" | "declConsts") {
                let mut inner = section.walk();
                for decl in section.named_children(&mut inner) {
                    self.declare_pascal_local(&mut names, decl);
                }
            }
        }
        names
    }
}
