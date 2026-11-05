//! Extract each applicable framework's contribution, preserving detection order and reference identity.

use super::{applicable_frameworks, FrameworkExtractionResult, FrameworkResolver};
use crate::shared::Language;
use std::sync::Arc;

pub fn extract_frameworks(
    file: &str,
    content: &str,
    language: Language,
    detected: &[Arc<dyn FrameworkResolver>],
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    for framework in applicable_frameworks(detected, language) {
        let extracted = framework.extract(file, content);
        result.nodes.extend(extracted.nodes);
        result.references.extend(extracted.references);
    }
    result
}
