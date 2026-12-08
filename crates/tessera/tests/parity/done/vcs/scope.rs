//! Which code a Done 9 site is in, which decides whether it is judged.

/// The kind of code a source file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Code the product ships: judged.
    Production,
    /// Test code and test helpers: exempt under server spec rule 19, listed, not judged.
    Test,
    /// A build script: not production code, listed, not judged.
    Build,
}
