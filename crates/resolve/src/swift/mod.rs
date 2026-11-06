//! Swift: the SwiftPM module of a file, the stdlib name lists, how a Swift reference to a type lands, how a bare call's
//! site limits what it means, and how argument labels pick an overload. Fork `swift-module.ts`, `swift-builtins.ts`,
//! `swift-type-visibility.ts`, and the Swift parts of `name-matcher.ts`.

pub(crate) mod builtins;
pub mod call_shape;
pub(crate) mod labels;
pub mod module;
pub mod type_visibility;
