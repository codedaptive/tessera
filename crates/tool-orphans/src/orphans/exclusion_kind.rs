//! `Exclusion`: what `exclusion` found for one added symbol.
//!
//! A plain enum, so it has no test; `exclusion_tests.rs` (`each_rule_in_order_or_kept_with_external_conformances`)
//! checks each variant through `exclusion`.

/// Which exclusion rule took one added symbol, or that none did.
#[derive(Debug, PartialEq)]
pub(super) enum Exclusion {
    /// A test, or inside one.
    Test,
    /// An entry point the runtime calls.
    Entry,
    /// An implementation (or a requirement of a used container).
    Implementation,
    /// A constructor of a used type.
    Constructor,
    /// Not excluded; with the external types its containing types conform to, when there are any.
    Kept(Option<Vec<String>>),
}
