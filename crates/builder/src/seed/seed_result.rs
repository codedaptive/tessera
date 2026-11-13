//! `SeedResult`: what a finished seed reports.

use super::SeedMethod;

/// How the index was copied, and the seed nonce stamped into it (the fork's `SeedResult`); the caller records the
/// nonce in the project registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeedResult {
    pub method: SeedMethod,
    pub nonce: String,
}
