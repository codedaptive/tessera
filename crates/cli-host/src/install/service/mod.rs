//! The per-user login service that keeps the one server running: a launchd LaunchAgent on macOS, a systemd user unit
//! on Linux (Windows has none). Its file's text, where it goes, and registering and removing it through
//! `InstallSystem`.

mod launchd_domain;
mod launchd_plist;
mod register_service;
mod remove_service;
mod service_env;
mod service_label;
mod service_manager;
mod service_manager_for_os;
mod service_path;
mod systemd_unit;
mod systemd_unit_name;
pub(crate) use register_service::register_service;
pub(crate) use remove_service::remove_service;
pub(crate) use service_manager::ServiceManager;
pub(crate) use service_path::service_path;
#[cfg(test)]
mod launchd_domain_tests;
#[cfg(test)]
mod launchd_plist_tests;
#[cfg(test)]
mod register_service_tests;
#[cfg(test)]
mod remove_service_tests;
#[cfg(test)]
mod service_env_tests;
#[cfg(test)]
mod service_manager_for_os_tests;
#[cfg(test)]
mod service_path_tests;
#[cfg(test)]
mod systemd_unit_tests;
