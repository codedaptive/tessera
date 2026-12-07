//! VB.NET files, projects, namespaces and the types around a line, read from the graph and the source (fork
//! vbnet-receivers.ts).

mod break_vb_tie;
mod prefer_vb_project;
mod read_vb_project_info;
mod same_vb_project;
mod vb_code;
mod vb_code_lines;
mod vb_enclosing_type;
mod vb_full_segments;
mod vb_header_lines;
mod vb_imported_namespaces;
mod vb_known_namespaces;
mod vb_members_named;
mod vb_module_members_named;
mod vb_namespace_around;
mod vb_namespace_named;
mod vb_nodes_by_qualified_name;
mod vb_project_file;
mod vb_project_info;
mod vb_project_of;
mod vb_project_types_named;
mod vb_type_kinds;
mod vb_types_around;
pub(crate) use break_vb_tie::break_vb_tie;
pub(crate) use prefer_vb_project::prefer_vb_project;
pub(crate) use read_vb_project_info::read_vb_project_info;
pub(crate) use same_vb_project::same_vb_project;
pub(crate) use vb_code::vb_code;
pub(crate) use vb_code_lines::vb_code_lines;
pub(crate) use vb_enclosing_type::vb_enclosing_type;
pub(crate) use vb_full_segments::vb_full_segments;
pub(crate) use vb_header_lines::vb_header_lines;
pub(crate) use vb_imported_namespaces::vb_imported_namespaces;
pub(crate) use vb_known_namespaces::vb_known_namespaces;
pub(crate) use vb_members_named::vb_members_named;
pub(crate) use vb_module_members_named::vb_module_members_named;
pub(crate) use vb_namespace_around::vb_namespace_around;
pub(crate) use vb_namespace_named::vb_namespace_named;
pub(crate) use vb_nodes_by_qualified_name::vb_nodes_by_qualified_name;
pub(crate) use vb_project_file::vb_project_file;
pub(crate) use vb_project_info::VbProjectInfo;
pub(crate) use vb_project_of::vb_project_of;
pub(crate) use vb_project_types_named::vb_project_types_named;
pub(crate) use vb_type_kinds::VB_TYPE_KINDS;
pub(crate) use vb_types_around::vb_types_around;
#[cfg(test)]
mod break_vb_tie_tests;
#[cfg(test)]
mod prefer_vb_project_tests;
#[cfg(test)]
mod read_vb_project_info_tests;
#[cfg(test)]
mod same_vb_project_tests;
#[cfg(test)]
mod vb_code_tests;
#[cfg(test)]
mod vb_code_lines_tests;
#[cfg(test)]
mod vb_enclosing_type_tests;
#[cfg(test)]
mod vb_full_segments_tests;
#[cfg(test)]
mod vb_header_lines_tests;
#[cfg(test)]
mod vb_imported_namespaces_tests;
#[cfg(test)]
mod vb_known_namespaces_tests;
#[cfg(test)]
mod vb_members_named_tests;
#[cfg(test)]
mod vb_module_members_named_tests;
#[cfg(test)]
mod vb_namespace_around_tests;
#[cfg(test)]
mod vb_namespace_named_tests;
#[cfg(test)]
mod vb_nodes_by_qualified_name_tests;
#[cfg(test)]
mod vb_project_file_tests;
#[cfg(test)]
mod vb_project_of_tests;
#[cfg(test)]
mod vb_project_types_named_tests;
#[cfg(test)]
mod vb_type_kinds_tests;
#[cfg(test)]
mod vb_types_around_tests;
