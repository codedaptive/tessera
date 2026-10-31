//! The engine: what every session of one server shares, its tools and its open projects.

mod engine;
mod engine_new;

pub use engine::Engine;

#[cfg(test)]
mod engine_new_tests;
#[cfg(test)]
mod engine_tests;
