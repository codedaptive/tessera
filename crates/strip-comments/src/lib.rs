//! Comment and string masking for source-text scans.

mod blank_rust_code;
mod is_ident_char;
pub mod strip_comments;
pub use blank_rust_code::blank_rust_code;
pub use is_ident_char::is_ident_char;
#[cfg(test)]
mod blank_rust_code_tests;
#[cfg(test)]
mod is_ident_char_tests;
