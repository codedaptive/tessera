//! Command-line terminal glyphs, duration formatting, index commands and server settings.

mod ansi_colors;
mod ansi_colors_enabled;
mod ascii_glyphs;
mod colors;
mod colors_paint;
mod plain_colors;
pub mod format_duration;
mod glyphs;
pub mod glyphs_for_terminal;
pub mod index_commands;
mod serve_env;
mod serve_env_from_process;
mod serve_mode;
mod supports_unicode;
mod unicode_glyphs;
pub use ansi_colors::ANSI_COLORS;
pub use ansi_colors_enabled::ansi_colors_enabled;
pub use ascii_glyphs::ASCII_GLYPHS;
pub use colors::Colors;
pub use plain_colors::PLAIN_COLORS;
pub use format_duration::format_duration;
pub use glyphs::Glyphs;
pub use glyphs_for_terminal::glyphs_for_terminal;
pub use serve_env::ServeEnv;
pub use serve_mode::ServeMode;
pub use supports_unicode::supports_unicode;
pub use unicode_glyphs::UNICODE_GLYPHS;
#[cfg(test)]
mod ansi_colors_enabled_tests;
#[cfg(test)]
mod ansi_colors_tests;
#[cfg(test)]
mod ascii_glyphs_tests;
#[cfg(test)]
mod colors_paint_tests;
#[cfg(test)]
mod colors_tests;
#[cfg(test)]
mod plain_colors_tests;
#[cfg(test)]
mod format_duration_tests;
#[cfg(test)]
mod glyphs_for_terminal_tests;
#[cfg(test)]
mod glyphs_tests;
#[cfg(any(test, feature = "test-support"))]
pub mod test_out;
#[cfg(test)]
mod serve_env_from_process_tests;
#[cfg(test)]
mod serve_env_tests;
#[cfg(test)]
mod serve_mode_tests;
#[cfg(test)]
mod supports_unicode_tests;
#[cfg(test)]
mod unicode_glyphs_tests;
