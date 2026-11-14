//! The CLI forms of the grep, blast and suspects tools: `tessera grep`, `tessera blast`, `tessera suspects`.

pub mod grep;
pub mod blast;
pub mod suspects;
mod commander_options;
#[cfg(test)]
mod commander_options_tests;
pub use blast::blast_command;
pub use grep::grep_command;
pub use suspects::suspects_command;
