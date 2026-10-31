//! `CommonJsDefault`: what `module.exports = ...` sets.

/// What a CommonJS module sets `module.exports` to.
#[derive(Debug, Clone, PartialEq)]
pub enum CommonJsDefault {
    /// `module.exports = require('./lib/express')`: the module it forwards.
    Source(String),
    /// `module.exports = createApplication`, `= function name(`, `= class Name`: the name it binds.
    Name(String),
}
