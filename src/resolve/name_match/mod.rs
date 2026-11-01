//! Name matching (fork `name-matcher.ts`, the language-neutral core): qualified name, `Receiver.method`, exact name,
//! and the scoring that picks among several same-named candidates.

mod ambiguous_name_ceiling;
mod closest_copy;
mod compute_path_proximity;
mod dir_segments;
mod ends_at_scope_boundary;
mod find_best_match;
mod gate_language_match;
mod is_decisive_same_file_match;
mod match_by_exact_name;
mod match_by_qualified_name;
mod match_class_method;
mod match_reference;
mod path_proximity_from_dirs;
mod prefer_call_site_file;
mod shared_dir_depth;

pub use gate_language_match::gate_language_match;
pub use match_by_exact_name::match_by_exact_name;
pub use match_by_qualified_name::match_by_qualified_name;
pub use match_class_method::match_class_method;
pub use match_reference::match_reference;
pub use prefer_call_site_file::prefer_call_site_file;
pub(crate) use shared_dir_depth::shared_dir_depth;

#[cfg(test)]
mod closest_copy_tests;
#[cfg(test)]
mod compute_path_proximity_tests;
#[cfg(test)]
mod dir_segments_tests;
#[cfg(test)]
mod ends_at_scope_boundary_tests;
#[cfg(test)]
mod find_best_match_tests;
#[cfg(test)]
mod gate_language_match_tests;
#[cfg(test)]
mod is_decisive_same_file_match_tests;
#[cfg(test)]
mod match_by_exact_name_tests;
#[cfg(test)]
mod match_by_qualified_name_tests;
#[cfg(test)]
mod match_class_method_tests;
#[cfg(test)]
mod match_reference_tests;
#[cfg(test)]
mod path_proximity_from_dirs_tests;
#[cfg(test)]
mod prefer_call_site_file_tests;
#[cfg(test)]
mod shared_dir_depth_tests;
