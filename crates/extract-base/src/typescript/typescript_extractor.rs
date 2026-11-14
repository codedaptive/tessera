//! The TypeScript walker configuration, fork 4fdda779 languages/typescript.ts:185-307. Stateless apart from the
//! language it reports; each file gets its own walker context.

use ::shared::Language;

/// `language` is `Typescript` or `Tsx`: it picks the grammar and is the language the walker stamps on nodes.
pub struct TypeScriptExtractor {
    pub language: Language,
}
