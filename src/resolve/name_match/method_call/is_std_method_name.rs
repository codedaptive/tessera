//! `is_std_method_name`: is a name one of a language's standard-library method names?

use crate::resolve::swift::builtins::is_swift_std_method_name;
use crate::shared::Language;

/// Whether `name` is a standard-library method name of `language` (fork `isStdMethodName`): a by-name guess on an
/// untyped receiver then needs the receiver to name the method's owner. Swift's list (`swift/builtins`); the Go, Rust,
/// Kotlin, C#, VB.NET, Dart, Python, Scala and Java lists come with those languages, and until then answer no.
pub(crate) fn is_std_method_name(language: Language, name: &str) -> bool {
    match language {
        Language::Swift => is_swift_std_method_name(name),
        _ => false,
    }
}
