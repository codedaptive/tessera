//! Source preparsing, C++ macro scans and C function-pointer sweeps.

mod cfnptr_sweep;
pub mod cppmacro;
pub mod preparse;
pub use cfnptr_sweep::*;
