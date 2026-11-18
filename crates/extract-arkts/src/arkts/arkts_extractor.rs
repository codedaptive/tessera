//! The ArkTS walker configuration, fork 4fdda779 src/extraction/languages/arkts.ts:97-136: TypeScript's
//! (`...typescriptExtractor`) with ArkTS's struct and call types and its decorator modifiers on top.

use ::extract_base::typescript::TypeScriptExtractor;
use ::shared::Language;

/// `inner` is TypeScript's configuration stamped with `Language::Arkts`; every mapping and hook ArkTS does not
/// define itself forwards to it, as the fork's object spread does.
pub struct ArktsExtractor {
    pub(super) inner: TypeScriptExtractor,
}

impl Default for ArktsExtractor {
    fn default() -> Self {
        Self { inner: TypeScriptExtractor { language: Language::Arkts } }
    }
}
