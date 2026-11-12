//! Moot Kit release checks over the repositories recorded by build.rs in `TESSERA_KIT_REPOS`.

mod check_kit_releases;
mod check_kit_releases_with;
mod kit_repo;
mod newer_release_tags;
mod parse_kit_repos;
pub use check_kit_releases::check_kit_releases;
pub use check_kit_releases_with::check_kit_releases_with;
pub use kit_repo::KitRepo;
pub use newer_release_tags::newer_release_tags;
pub use parse_kit_repos::parse_kit_repos;
#[cfg(test)]
mod check_kit_releases_with_tests;
#[cfg(test)]
mod kit_repo_tests;
#[cfg(test)]
mod newer_release_tags_tests;
#[cfg(test)]
mod parse_kit_repos_tests;
