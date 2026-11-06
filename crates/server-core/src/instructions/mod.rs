//! server-core's modules from the server lane.

mod server_instructions;
pub use server_instructions::SERVER_INSTRUCTIONS;
#[cfg(test)]
mod server_instructions_tests;
