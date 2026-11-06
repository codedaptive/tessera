//! Project scan defaults shared by index operations and watcher sources.

mod project_scan_config;

pub(in crate::sync) use project_scan_config::project_scan_config;

#[cfg(test)]
mod project_scan_config_tests;
