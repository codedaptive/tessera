//! `Directive`: the kinds the fork's `directiveKind` (`src/extraction/vue-template-calls.ts`) tells apart.

/// What an attribute is to Vue's template compiler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Directive {
    /// `v-for`: aliases, then the source expression.
    For,
    /// A slot-props pattern: `#name`, `v-slot`, `v-slot:name`, Vue 2's `slot-scope` and `scope`.
    Slot,
    /// An event handler: `@x`, `v-on`, `v-on:x`.
    On,
    /// An expression: `:x` and `.x` (`v-bind` and its `.prop` shorthand), `v-bind`, `v-if`, `v-model`, custom `v-*`.
    Expr,
}
