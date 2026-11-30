//! C++ member calls by receiver (fork name-matcher.ts `matchMethodCall`'s C++ branches, `matchCppCallChain`,
//! `matchCppImplicitThisCall`; cpp-constructor.ts `matchCppConstructor`).

mod cpp_class_written;
mod cpp_code_lines;
mod cpp_data_member;
mod cpp_declarator_type;
mod cpp_enclosing_classes;
mod cpp_implicit_receiver;
mod cpp_implicit_this_method;
mod cpp_lacks_method;
mod cpp_member_operator;
mod cpp_member_owner;
mod cpp_method_of;
mod cpp_receiver_decl;
mod cpp_receiver_declaration;
mod cpp_return_class;
mod cpp_typed_receiver_method;
mod is_cpp_library_type;
mod is_cpp_word_char;
mod match_cpp_call_chain;
mod match_cpp_constructor;
mod match_cpp_receiver_call;
pub(crate) use match_cpp_receiver_call::match_cpp_receiver_call;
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
mod cpp_member_operator_tests;
#[cfg(test)]
mod cpp_member_owner_tests;
#[cfg(test)]
mod cpp_method_of_tests;
#[cfg(test)]
mod cpp_receiver_declaration_tests;
#[cfg(test)]
mod cpp_return_class_tests;
#[cfg(test)]
mod cpp_typed_receiver_method_tests;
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
