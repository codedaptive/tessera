//! Configuration-language and configuration-leaf classification for node handlers.

pub mod is_config_language;
pub mod is_config_leaf_node;
pub use is_config_language::is_config_language;
pub use is_config_leaf_node::is_config_leaf_node;
#[cfg(test)]
mod is_config_language_tests;
#[cfg(test)]
mod is_config_leaf_node_tests;
