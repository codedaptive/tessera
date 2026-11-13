//! Java and Kotlin imports name a declaration by its fully qualified name (`import com.example.Bar`), not a file: they
//! resolve through the qualified-name index (fork `resolveJvmImport`, `import-resolver.ts:2658-2697`).

mod kmp_build_target;
mod kmp_source_set;
mod pick_closest_jvm_candidate;
mod pick_jvm_declaration;
mod resolve_jvm_import;
pub(crate) use resolve_jvm_import::resolve_jvm_import;
#[cfg(test)]
mod test_fixture;
#[cfg(test)]
mod resolve_jvm_import_tests;
#[cfg(test)]
mod pick_closest_jvm_candidate_tests;
#[cfg(test)]
mod kmp_source_set_tests;
#[cfg(test)]
mod kmp_build_target_tests;
#[cfg(test)]
mod pick_jvm_declaration_tests;
#[cfg(test)]
mod import_strategy_impl_tests;
