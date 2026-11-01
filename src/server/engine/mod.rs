//! The engine: what every session of one server shares, its tools, its open projects and its index builder.

mod engine;
mod engine_new;
mod engine_with_builder;

pub use engine::Engine;

#[cfg(test)]
mod engine_new_tests;
#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod engine_with_builder_tests;
