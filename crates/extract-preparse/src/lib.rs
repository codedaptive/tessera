//! Source preparsing, C/C++ walker extractors, C++ macro scans and C function-pointer sweeps.

pub mod ccpp;
mod cfnptr_sweep;
pub mod cppmacro;
pub mod preparse;
pub use cfnptr_sweep::*;
