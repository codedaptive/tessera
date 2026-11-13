//! The fork's language and kind sets for JSX rendering (4fdda779 callback-synthesizer.ts:64-66, 72, 2034, 2042).

use ::shared::{Language, NodeKind};

/// The most children one parent renders an edge to (4fdda779 callback-synthesizer.ts:72).
pub(super) const MAX_JSX_CHILDREN: usize = 30;

/// `JS_FAMILY` (4fdda779 callback-synthesizer.ts:64).
pub(crate) fn is_js_family(language: Language) -> bool {
    matches!(
        language,
        Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx
    )
}

/// `JSX_FAMILY`, the languages that can write JSX: not TypeScript's `.ts` files (4fdda779
/// callback-synthesizer.ts:66).
pub(super) fn is_jsx_family(language: Language) -> bool {
    matches!(language, Language::Tsx | Language::Jsx | Language::Javascript)
}

/// `JSX_CHILD_LANGUAGES`: a tie between same-named candidates goes to one of these (4fdda779
/// callback-synthesizer.ts:2042).
pub(super) fn is_jsx_child_language(language: Language) -> bool {
    is_js_family(language) || matches!(language, Language::Vue | Language::Svelte)
}

/// `JSX_CHILD_KINDS`: a tag names a component, function or class; one that names only a type is markup
/// (4fdda779 callback-synthesizer.ts:2034).
pub(super) fn is_jsx_child_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Component | NodeKind::Function | NodeKind::Class)
}
