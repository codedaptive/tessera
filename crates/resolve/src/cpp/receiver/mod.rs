//! C++ member calls by receiver (fork name-matcher.ts `matchMethodCall`'s C++ branches, `matchCppCallChain`,
//! `matchCppImplicitThisCall`; cpp-constructor.ts `matchCppConstructor`).

mod cpp_call_arguments;
mod cpp_class_written;
mod cpp_code_lines;
mod cpp_data_member;
mod cpp_declarator_type;
mod cpp_enclosing_classes;
mod cpp_implicit_receiver;
mod cpp_implicit_this_method;
mod cpp_lacks_method;
mod cpp_macro_method_head;
mod cpp_member_operator;
mod cpp_member_owner;
mod cpp_method_of;
mod cpp_overload_fit;
mod cpp_overload_for;
mod cpp_overload_parameters;
mod cpp_parameter_type;
mod cpp_paren_list_after;
mod cpp_paren_list_in;
mod cpp_receiver_decl;
mod cpp_receiver_declaration;
mod cpp_return_class;
mod cpp_typed_receiver_method;
mod cpp_without_comments;
mod is_cpp_deleted_function;
mod is_cpp_library_type;
mod is_cpp_word_char;
mod match_cpp_call_chain;
mod match_cpp_constructor;
mod match_cpp_receiver_call;
mod non_type_tokens;
pub(crate) use cpp_paren_list_after::cpp_paren_list_after;
pub(crate) use match_cpp_receiver_call::match_cpp_receiver_call;
#[cfg(test)]
mod cpp_call_arguments_tests;
#[cfg(test)]
mod cpp_class_written_tests;
#[cfg(test)]
mod cpp_code_lines_tests;
#[cfg(test)]
mod cpp_data_member_tests;
#[cfg(test)]
mod cpp_declarator_type_tests;
#[cfg(test)]
mod cpp_enclosing_classes_tests;
#[cfg(test)]
mod cpp_implicit_receiver_tests;
#[cfg(test)]
mod cpp_implicit_this_method_tests;
#[cfg(test)]
mod cpp_lacks_method_tests;
#[cfg(test)]
mod cpp_macro_method_head_tests;
#[cfg(test)]
mod cpp_member_operator_tests;
#[cfg(test)]
mod cpp_member_owner_tests;
#[cfg(test)]
mod cpp_method_of_tests;
#[cfg(test)]
mod cpp_overload_fit_tests;
#[cfg(test)]
mod cpp_overload_for_tests;
#[cfg(test)]
mod cpp_overload_parameters_tests;
#[cfg(test)]
mod cpp_parameter_type_tests;
#[cfg(test)]
mod cpp_paren_list_after_tests;
#[cfg(test)]
mod cpp_paren_list_in_tests;
#[cfg(test)]
mod cpp_receiver_declaration_tests;
#[cfg(test)]
mod cpp_return_class_tests;
#[cfg(test)]
mod cpp_typed_receiver_method_tests;
#[cfg(test)]
mod cpp_without_comments_tests;
#[cfg(test)]
mod is_cpp_deleted_function_tests;
#[cfg(test)]
mod is_cpp_library_type_tests;
#[cfg(test)]
mod is_cpp_word_char_tests;
#[cfg(test)]
mod match_cpp_call_chain_tests;
#[cfg(test)]
mod match_cpp_constructor_tests;
#[cfg(test)]
mod match_cpp_receiver_call_tests;
