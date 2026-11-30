//! Java, Kotlin and Scala calls on a typed receiver (fork `matchMethodCall`'s JVM branches): the receiver's type
//! read from its declaration (`jvm_local_receiver_type`, Java types spelled by `jvm_type_name`), a Java field's
//! (`java_field_type`, `java_field_signature_type`) or a chain of fields' (`java_field_chain_type`), the project type a
//! Java type names (`java_type_ref` over `jvm_type_decls`), a Java static field's value
//! (`match_java_static_field_call`), and the method looked up on it (`match_jvm_receiver_call`).

mod java_field_chain_type;
mod java_field_signature_type;
mod java_field_type;
mod java_type_ref;
mod jvm_local_receiver_type;
mod jvm_type_decls;
mod jvm_type_name;
mod match_java_static_field_call;
mod match_jvm_receiver_call;
mod names_method_owner;
pub(crate) use match_jvm_receiver_call::match_jvm_receiver_call;
#[cfg(test)]
mod java_field_chain_type_tests;
#[cfg(test)]
mod java_field_signature_type_tests;
#[cfg(test)]
mod java_field_type_tests;
#[cfg(test)]
mod java_type_ref_tests;
#[cfg(test)]
mod jvm_local_receiver_type_tests;
#[cfg(test)]
mod jvm_type_decls_tests;
#[cfg(test)]
mod jvm_type_name_tests;
#[cfg(test)]
mod match_java_static_field_call_tests;
#[cfg(test)]
mod match_jvm_receiver_call_tests;
#[cfg(test)]
mod names_method_owner_tests;
