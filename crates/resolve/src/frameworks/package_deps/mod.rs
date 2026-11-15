//! The dependencies a project's `package.json` manifests declare, for framework detection
//! (fork frameworks/package-deps.ts).

mod declared_dependencies;
mod deep_script_directories;
mod depends_on;
mod max_manifests;
use declared_dependencies::declared_dependencies;
pub(crate) use depends_on::depends_on;
#[cfg(test)]
mod declared_dependencies_tests;
#[cfg(test)]
mod deep_script_directories_tests;
#[cfg(test)]
mod depends_on_tests;
#[cfg(test)]
mod max_manifests_tests;
