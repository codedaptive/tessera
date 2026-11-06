//! resolve's modules from the resolve lane.

pub mod driver;
pub mod frameworks;
pub mod name_match;
pub mod objc;
pub mod rust;
pub mod store_driver;
pub mod swift;

#[cfg(test)]
mod test_support;
