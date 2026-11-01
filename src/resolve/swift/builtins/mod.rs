//! Swift standard-library name lists the resolver reads (fork `swift-builtins.ts`): the methods a call needs receiver
//! evidence for, and the raw-value types an enum's inheritance clause may name.

mod is_swift_raw_value_type;
mod is_swift_std_method_name;
mod swift_raw_value_types;
mod swift_std_methods;

pub(crate) use is_swift_raw_value_type::is_swift_raw_value_type;
pub(crate) use is_swift_std_method_name::is_swift_std_method_name;

#[cfg(test)]
mod is_swift_raw_value_type_tests;
#[cfg(test)]
mod is_swift_std_method_name_tests;
