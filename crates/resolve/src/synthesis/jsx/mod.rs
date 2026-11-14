//! The jsx-render synthesis pass: each parent to the JSX children it renders and each wrapper component to what it
//! wraps (4fdda779 callback-synthesizer.ts:2033-2796), and the files a JSX file's tags are read through.

mod binding_element_at;
mod binds_pattern;
mod code_scan;
mod declared_inside;
mod destructures;
mod file_tags;
mod file_tags_destructured_at_top;
mod file_tags_parent_edges;
mod file_tags_scoped_child;
mod file_tags_span_of;
mod functions_around;
mod has_markup;
mod imported_tag_modules;
mod is_out_of_repo_import;
mod jsx_child;
mod jsx_child_edges;
mod jsx_file;
mod jsx_file_export_of;
mod jsx_file_imports;
mod jsx_file_mappings;
mod jsx_file_own_value;
mod jsx_languages;
mod jsx_tags;
mod key_opens_element;
mod language_for_jsx_file;
mod line_end;
mod line_owners;
mod line_owners_owns;
mod named_child;
mod opens_parameters;
mod opens_tag;
mod own_lines_bind;
mod project_import;
mod push_rendered;
mod scope_binds;
mod span_tags;
mod span_tags_destructured_by;
mod top_level_patterns;
mod wrapped_child;
mod wrapper_edges;
mod wraps_component;
mod written_bare;

pub(crate) use has_markup::has_markup;
pub use imported_tag_modules::imported_tag_modules;
pub use jsx_child_edges::jsx_child_edges;
pub(crate) use jsx_languages::is_js_family;
pub(crate) use wraps_component::wraps_component;

#[cfg(test)]
mod jsx_child_edges_tests;
#[cfg(test)]
mod imported_tag_modules_tests;
#[cfg(test)]
mod destructures_tests;
#[cfg(test)]
mod is_out_of_repo_import_tests;
#[cfg(test)]
mod jsx_tags_tests;
#[cfg(test)]
mod line_owners_tests;
#[cfg(test)]
mod opens_tag_tests;
#[cfg(test)]
mod own_lines_bind_tests;
#[cfg(test)]
mod top_level_patterns_tests;
#[cfg(test)]
mod written_bare_tests;
