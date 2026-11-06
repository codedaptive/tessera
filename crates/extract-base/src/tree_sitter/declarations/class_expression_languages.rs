//! Languages whose `class` node is a class expression (f2b04c92 tree-sitter.ts:467).

use crate::shared::Language;

/// The TS/JS family and ArkTS: there a `class` is a class only when named, never exported by its own name,
/// and its head is its signature.
pub(crate) const CLASS_EXPRESSION_LANGUAGES: [Language; 5] = [
    Language::Typescript,
    Language::Tsx,
    Language::Javascript,
    Language::Jsx,
    Language::Arkts,
];
