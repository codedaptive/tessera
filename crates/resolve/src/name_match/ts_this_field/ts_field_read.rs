//! `TsFieldRead`: what one class-body line declares about a field.

/// The declaration of a field one line holds (fork `TsFieldOnLine`, `name-matcher.ts:30087`, built by `tsFieldMatch`
/// :30145-30165, read as `tsFieldRead` :30371-30383 would use it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TsFieldRead {
    /// A named type: `next: Service`, `child = new Service()`.
    Type(String),
    /// A declaration this port does not read: a `typeof` value type (the fork resolves an object literal's member,
    /// `tsFieldCall` :31000-31011), a wrapper `this._register(new X())` or an injector `inject(X)` (:30140-30141,
    /// checked by `tsWrapperReturnsArgument` and `tsInjectsInstance`).
    Unhandled,
}
