//! `TsFieldRead`: what a TS/JS class or one of its bases declares a field as, for a this-field call.

/// A field's declaration as `ts_field_through_bases` hands it to `match_ts_this_field_call`, read from the line that
/// declares it (`TsFieldLine`, fork `tsFieldRead` :30371-30383).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TsFieldRead {
    /// A named type: `next: Service`, `child = new Service()`, or a wrapper's argument
    /// `this._register(new Service())` when the wrapper returns it.
    Type(String),
    /// A declaration this port does not read: a `typeof` value type (the fork resolves an object literal's member,
    /// `tsFieldCall` :31000-31011), or an injector `inject(X)` or `createInstance(X)`, bare or inside a wrapper that
    /// returns its argument (the fork asks `tsInjectsInstance` :30396-30410).
    Unhandled,
}
