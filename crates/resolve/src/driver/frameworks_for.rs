//! The detected frameworks whose resolution reads a language.

use super::ReferenceResolver;
use crate::frameworks::resolving_frameworks;
use crate::frameworks::FrameworkResolver;
use ::shared::Language;
use std::sync::Arc;

impl ReferenceResolver<'_> {
    pub(super) fn frameworks_for(&self, language: Language) -> Vec<Arc<dyn FrameworkResolver>> {
        self.frameworks_by_language
            .borrow_mut()
            .entry(language)
            .or_insert_with(|| resolving_frameworks(&self.detected_frameworks, language))
            .clone()
    }
}
