//! Framework registry, scoped resolution and extraction for Svelte, Rust, Swift and the Swift–Objective-C bridge.

pub mod applicable_frameworks;
pub mod extract_frameworks;
mod framework_attempt;
mod framework_extraction_result;
mod framework_registry;
mod framework_registry_all;
mod framework_registry_default;
mod framework_registry_detect;
mod framework_registry_get;
mod framework_registry_register;
mod framework_resolver;
mod framework_result;
mod is_name_pick_eligible;
mod pick_by_name_and_kind;
pub mod resolving_frameworks;
mod route_node;
mod rust;
mod source_site;
mod svelte;
mod swift;
mod swift_objc;
pub use applicable_frameworks::applicable_frameworks;
pub use extract_frameworks::extract_frameworks;
pub(crate) use framework_attempt::FrameworkAttempt;
pub use framework_extraction_result::FrameworkExtractionResult;
pub use framework_registry::FrameworkRegistry;
pub use framework_resolver::FrameworkResolver;
pub use resolving_frameworks::resolving_frameworks;
#[cfg(test)]
mod applicable_frameworks_tests;
#[cfg(test)]
mod extract_frameworks_tests;
#[cfg(test)]
mod framework_registry_all_tests;
#[cfg(test)]
mod framework_registry_default_tests;
#[cfg(test)]
mod framework_registry_detect_tests;
#[cfg(test)]
mod framework_registry_get_tests;
#[cfg(test)]
mod framework_registry_register_tests;
#[cfg(test)]
mod framework_resolver_tests;
#[cfg(test)]
mod framework_result_tests;
#[cfg(test)]
mod is_name_pick_eligible_tests;
#[cfg(test)]
mod pick_by_name_and_kind_tests;
#[cfg(test)]
mod resolving_frameworks_tests;
#[cfg(test)]
mod route_node_tests;
#[cfg(test)]
mod source_site_tests;
#[cfg(test)]
pub(crate) mod test_support;
