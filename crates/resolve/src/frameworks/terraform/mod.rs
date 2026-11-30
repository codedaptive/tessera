//! The Terraform framework resolver (fork 4fdda779 src/resolution/frameworks/terraform.ts): directory-scoped
//! references and the `module.M:` bridges across module boundaries.

mod join_relative;
mod nearest_ancestor_match;
mod parent_of;
mod read_node_span_match;
mod resolve_remote_output;
mod resolve_scoped_module_ref;
mod resolve_terraform;
mod terraform_framework;

pub(super) use terraform_framework::TerraformFramework;

#[cfg(test)]
mod join_relative_tests;
#[cfg(test)]
mod nearest_ancestor_match_tests;
#[cfg(test)]
mod parent_of_tests;
#[cfg(test)]
mod read_node_span_match_tests;
#[cfg(test)]
mod resolve_remote_output_tests;
#[cfg(test)]
mod resolve_scoped_module_ref_tests;
#[cfg(test)]
mod resolve_terraform_tests;
#[cfg(test)]
mod terraform_framework_tests;
#[cfg(test)]
mod test_fixture;
