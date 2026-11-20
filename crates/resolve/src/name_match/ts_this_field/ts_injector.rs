//! `TsInjector`: which injector a TS/JS field initializer calls.

/// The injector that hands a field its value (fork `TsInjector`, `name-matcher.ts:30082`); `ts_injects_instance`
/// decides whether it hands back an instance of the class it is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TsInjector {
    /// `inject(X)` or `inject<X>(KEY)`.
    Inject,
    /// `createInstance(X, …)`, on any receiver: `this._instaService.createInstance(X)`.
    CreateInstance,
}
