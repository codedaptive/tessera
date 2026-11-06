//! Built-in constructor shapes remain active even when a language adds extra shapes.

use super::super::LanguageExtractor;

pub(crate) fn is_instantiation(kind: &str, extractor: &dyn LanguageExtractor) -> bool {
    matches!(
        kind,
        "new_expression"
            | "object_creation_expression"
            | "instance_creation_expression"
            | "composite_literal"
            | "struct_expression"
            | "instance_expression"
    ) || extractor.instantiation_types().contains(&kind)
}
