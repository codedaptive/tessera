//! Rust's shared call-shape eligibility, read from original source without activating another language.

mod is_rust_call_target;
mod rust_call_receiver_name;
mod rust_call_shape;
mod rust_call_shape_kind;
mod rust_tuple_receiver;

pub(crate) use is_rust_call_target::is_rust_call_target;
pub(crate) use rust_call_receiver_name::rust_call_receiver_name;
pub(crate) use rust_call_shape::rust_call_shape;
pub(crate) use rust_call_shape_kind::RustCallShapeKind;
pub(crate) use rust_tuple_receiver::rust_tuple_receiver;

#[cfg(test)]
mod is_rust_call_target_tests;
#[cfg(test)]
mod rust_call_receiver_name_tests;
#[cfg(test)]
mod rust_call_shape_tests;
#[cfg(test)]
mod rust_tuple_receiver_tests;
