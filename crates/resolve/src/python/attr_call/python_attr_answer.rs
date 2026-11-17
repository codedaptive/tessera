//! The type a Python class attribute holds, or that no class says.

use super::PythonTypeAnswer;

/// What `owner.attr` holds (fork `pythonAttrClass`' result type, name-matcher.ts:28697,
/// `PythonTypeAnswer | 'absent'`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PythonAttrAnswer {
    /// The owner or a base mentions the attribute, or a base from outside the project supplies it.
    Typed(PythonTypeAnswer),
    /// No class in the hierarchy mentions the attribute, and no base from outside the project can supply it.
    Absent,
}
