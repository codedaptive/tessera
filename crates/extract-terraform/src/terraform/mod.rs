//! Terraform block and reference hooks for the shared native tree-sitter walker (the fork's
//! `src/extraction/languages/terraform.ts`).

mod block_decl;
mod block_header;
mod collect_references;
mod describe_block;
mod emit_locals;
mod emit_module_providers_refs;
mod emit_module_wiring;
mod emit_provider_selection_ref;
mod emit_ref_from_variable_expr;
mod emit_references_in_body;
mod emit_refs_options;
mod find_string_lit;
mod handle_declared_block;
mod named_child_of_kind;
mod provider_selection_from_expr;
mod push_ref;
mod qualify_reference;
mod read_block_header;
mod read_string_attr;
mod reference_tfvars_assignment;
mod string_lit_value;
mod terraform_extractor;
mod terraform_hooks;
mod terraform_language;
use block_decl::BlockDecl;
use block_header::BlockHeader;
use collect_references::collect_references;
use describe_block::describe_block;
use emit_locals::emit_locals;
use emit_module_providers_refs::emit_module_providers_refs;
use emit_module_wiring::emit_module_wiring;
use emit_provider_selection_ref::emit_provider_selection_ref;
use emit_ref_from_variable_expr::emit_ref_from_variable_expr;
use emit_references_in_body::emit_references_in_body;
use emit_refs_options::EmitRefsOptions;
use find_string_lit::find_string_lit;
use handle_declared_block::handle_declared_block;
use named_child_of_kind::named_child_of_kind;
use provider_selection_from_expr::provider_selection_from_expr;
use push_ref::push_ref;
use qualify_reference::qualify_reference;
use read_block_header::read_block_header;
use read_string_attr::read_string_attr;
use reference_tfvars_assignment::reference_tfvars_assignment;
use string_lit_value::string_lit_value;
pub use terraform_extractor::TerraformExtractor;
#[cfg(test)]
mod collect_references_tests;
#[cfg(test)]
mod describe_block_tests;
#[cfg(test)]
mod emit_locals_tests;
#[cfg(test)]
mod emit_module_providers_refs_tests;
#[cfg(test)]
mod emit_module_wiring_tests;
#[cfg(test)]
mod emit_provider_selection_ref_tests;
#[cfg(test)]
mod emit_ref_from_variable_expr_tests;
#[cfg(test)]
mod emit_references_in_body_tests;
#[cfg(test)]
mod find_string_lit_tests;
#[cfg(test)]
mod handle_declared_block_tests;
#[cfg(test)]
mod named_child_of_kind_tests;
#[cfg(test)]
mod provider_selection_from_expr_tests;
#[cfg(test)]
mod push_ref_tests;
#[cfg(test)]
mod qualify_reference_tests;
#[cfg(test)]
mod read_block_header_tests;
#[cfg(test)]
mod read_string_attr_tests;
#[cfg(test)]
mod reference_tfvars_assignment_tests;
#[cfg(test)]
mod string_lit_value_tests;
#[cfg(test)]
mod terraform_hooks_tests;
#[cfg(test)]
mod terraform_language_tests;
#[cfg(test)]
mod test_support;
