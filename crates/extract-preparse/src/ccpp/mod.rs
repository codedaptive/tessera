//! C and C++'s error-recovering language extractors, matching `cExtractor` and `cppExtractor` in languages/c-cpp.ts
//! at 4fdda779. They live here to use `pre_parse` and the macro scanner's `normalize_cpp_return_type`. The three C
//! declaration helpers `objcExtractor` imports from c-cpp.ts are public for `extract-objc`.

mod c_declarator_identifier;
mod c_extractor;
mod c_hooks;
mod c_include_import;
mod c_language;
mod c_metadata;
mod c_type_alias_kind;
mod cpp_defined_name;
mod cpp_extractor;
mod cpp_hooks;
mod cpp_language;
mod cpp_metadata;
mod cpp_qualified_id_name;
mod cpp_specialized_function_name;
mod cpp_written_class_parts;
mod defining_declaration;
mod extract_cpp_qualified_method_name;
mod extract_cpp_receiver_type;
mod extract_cpp_return_type;
mod find_declarator_qualified_id;
mod is_const_declaration;
mod is_cpp_constructor_declaration;
mod is_cpp_pure_virtual_method_decl;
mod is_macro_misparsed_type_decl;
mod js_trimmed;
mod recover_cpp_macro_defined_name;
mod recover_mangled_cpp_name;
mod recover_single_arg_macro_defined_name;
mod unnamed_type_variable_name;

pub use c_extractor::CExtractor;
pub use cpp_extractor::CppExtractor;
pub use defining_declaration::defining_declaration;
pub use is_const_declaration::is_const_declaration;
pub use unnamed_type_variable_name::unnamed_type_variable_name;

#[cfg(test)]
mod c_extractor_tests;
#[cfg(test)]
mod cpp_extractor_tests;
#[cfg(test)]
mod c_declarator_identifier_tests;
#[cfg(test)]
mod c_hooks_tests;
#[cfg(test)]
mod c_include_import_tests;
#[cfg(test)]
mod c_language_tests;
#[cfg(test)]
mod c_metadata_tests;
#[cfg(test)]
mod c_type_alias_kind_tests;
#[cfg(test)]
mod cpp_defined_name_tests;
#[cfg(test)]
mod cpp_hooks_tests;
#[cfg(test)]
mod cpp_language_tests;
#[cfg(test)]
mod cpp_metadata_tests;
#[cfg(test)]
mod cpp_qualified_id_name_tests;
#[cfg(test)]
mod cpp_specialized_function_name_tests;
#[cfg(test)]
mod cpp_written_class_parts_tests;
#[cfg(test)]
mod defining_declaration_tests;
#[cfg(test)]
mod extract_cpp_qualified_method_name_tests;
#[cfg(test)]
mod extract_cpp_receiver_type_tests;
#[cfg(test)]
mod extract_cpp_return_type_tests;
#[cfg(test)]
mod find_declarator_qualified_id_tests;
#[cfg(test)]
mod is_const_declaration_tests;
#[cfg(test)]
mod is_cpp_constructor_declaration_tests;
#[cfg(test)]
mod is_cpp_pure_virtual_method_decl_tests;
#[cfg(test)]
mod is_macro_misparsed_type_decl_tests;
#[cfg(test)]
mod js_trimmed_tests;
#[cfg(test)]
mod recover_cpp_macro_defined_name_tests;
#[cfg(test)]
mod recover_mangled_cpp_name_tests;
#[cfg(test)]
mod recover_single_arg_macro_defined_name_tests;
#[cfg(test)]
mod unnamed_type_variable_name_tests;
