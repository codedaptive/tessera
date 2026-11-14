//! `DartHead`: what a Dart type declaration's head says about its supertypes.

/// A Dart type declaration's head (fork `dartHeadOf`, `name-matcher.ts:6185-6209`). Read by `DartHead::of`.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct DartHead {
    /// The simple names it extends, mixes in, implements, or (an extension or mixin) sits `on`, in order.
    pub(crate) supers: Vec<String>,
    /// Whether it is an `extension` (not an `extension type`), whose one supertype is the type it extends.
    pub(crate) extension: bool,
}
