//! `is_std_method_name`: is a name one of a language's standard-library method names?

use super::python_std_method_name::python_std_method_name;
use super::rust_std_method_name::rust_std_method_name;
use crate::swift::builtins::is_swift_std_method_name;
use ::shared::Language;

/// Whether `name` is a standard-library method name of `language` (fork `isStdMethodName`): a by-name guess on an
/// untyped receiver then needs the receiver to name the method's owner. Swift's list (`swift/builtins`), Rust's broad
/// shared list and Python's (`python_std_method_name`, name-matcher.ts:6732-6739) are ported; other languages' lists
/// come with those languages, and until then answer no (the JS family has none in the fork's `stdMethodNames`,
/// :6818-6833).
/// Returns true when `name` is on `language`'s list. `method_name_strategy` (the by-name method guess) calls it; it is
/// public for the tools lane's `tool-suspects` (its std-collision flag).
pub fn is_std_method_name(language: Language, name: &str) -> bool {
    match language {
        Language::Swift => is_swift_std_method_name(name),
        Language::Rust => rust_std_method_name(name),
        Language::Python => python_std_method_name(name),
        _ => false,
    }
}
