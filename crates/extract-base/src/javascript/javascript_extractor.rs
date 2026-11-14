//! The JavaScript walker configuration, fork 4fdda779 languages/javascript.ts:5-103. Stateless apart from the
//! language it reports; each file gets its own walker context.

use ::shared::Language;

/// `language` is `Javascript` or `Jsx`: both parse with the JavaScript grammar, and it is the language the
/// walker stamps on nodes.
pub struct JavaScriptExtractor {
    pub language: Language,
}
