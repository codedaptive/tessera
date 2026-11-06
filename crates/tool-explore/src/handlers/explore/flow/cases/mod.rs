//! Written switch and match guards, separated by grammar.

use super::branch_condition_text;
use super::BranchGuard;
mod branch_case_label;
pub(super) use branch_case_label::branch_case_label;
mod branch_case_grandparent;
pub(super) use branch_case_grandparent::branch_case_grandparent;
mod branch_case_js;
pub(super) use branch_case_js::branch_case_js;
mod branch_case_c;
pub(super) use branch_case_c::branch_case_c;
mod branch_case_go;
pub(super) use branch_case_go::branch_case_go;
mod branch_case_swift;
pub(super) use branch_case_swift::branch_case_swift;
mod branch_case_kotlin;
pub(super) use branch_case_kotlin::branch_case_kotlin;
mod branch_case_python;
pub(super) use branch_case_python::branch_case_python;
mod branch_case_java;
pub(super) use branch_case_java::branch_case_java;
mod branch_case_csharp_section;
pub(super) use branch_case_csharp_section::branch_case_csharp_section;
mod branch_case_csharp_arm;
pub(super) use branch_case_csharp_arm::branch_case_csharp_arm;
#[cfg(test)]
mod branch_case_c_tests;
#[cfg(test)]
mod branch_case_csharp_arm_tests;
#[cfg(test)]
mod branch_case_csharp_section_tests;
#[cfg(test)]
mod branch_case_go_tests;
#[cfg(test)]
mod branch_case_grandparent_tests;
#[cfg(test)]
mod branch_case_java_tests;
#[cfg(test)]
mod branch_case_js_tests;
#[cfg(test)]
mod branch_case_kotlin_tests;
#[cfg(test)]
mod branch_case_label_tests;
#[cfg(test)]
mod branch_case_python_tests;
#[cfg(test)]
mod branch_case_swift_tests;
