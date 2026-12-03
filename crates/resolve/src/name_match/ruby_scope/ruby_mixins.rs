//! `RubyMixins`: what one Ruby class or module declaration adds to its ancestors.

/// What one declaration of a Ruby class or module adds to its ancestors, each list in the order Ruby looks there
/// (fork `RubyMixins`, `name-matcher.ts:8906-8912`). Read by `ruby_mixins_of`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct RubyMixins {
    pub(crate) prepended: Vec<String>,
    pub(crate) included: Vec<String>,
    pub(crate) extended: Vec<String>,
    pub(crate) superclass: Option<String>,
}
