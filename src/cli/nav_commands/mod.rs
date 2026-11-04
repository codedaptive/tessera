//! Navigation commands answer from existing indexes through owner APIs.

mod graph;
mod listing;
pub(crate) mod support;

pub(crate) use listing::nav_command;
