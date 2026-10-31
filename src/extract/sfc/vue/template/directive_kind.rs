//! `directive_kind`: the fork's `directiveKind` (`src/extraction/vue-template-calls.ts`).

use super::Directive;

/// What the attribute `name` is to Vue, in the fork's order of checks; None for plain HTML.
pub(crate) fn directive_kind(name: &str) -> Option<Directive> {
    if name == "v-for" {
        return Some(Directive::For);
    }
    let slot = name == "v-slot" || name.starts_with("v-slot:") || name == "slot-scope" || name == "scope";
    if name.starts_with('#') || slot {
        return Some(Directive::Slot);
    }
    if name.starts_with('@') || name == "v-on" || name.starts_with("v-on:") {
        return Some(Directive::On);
    }
    if name.starts_with(':') || name.starts_with('.') || name.starts_with("v-") {
        return Some(Directive::Expr);
    }
    None
}
