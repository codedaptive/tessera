//! Source preparsing, the C/C++, C# and Kotlin walker extractors, C++ macro scans and C function-pointer sweeps.

pub mod ccpp;
mod cfnptr_sweep;
pub mod cppmacro;
pub mod csharp;
pub mod kotlin;
pub mod preparse;
pub use cfnptr_sweep::*;
