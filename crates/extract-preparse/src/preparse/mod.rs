//! The fork's `preParse` hooks for the kernel's languages that have one in the work order (C, C++, C#, Kotlin),
//! applied by `extract_file` before the kernel call as the fork's `src/extraction/kernel/index.ts` hoists them. Every
//! pass is offset-preserving on the fork's terms: it works on the source's UTF-16 code units (`::source_files::js`),
//! so the kernel reads the same text, and the same lines and columns, as it reads in the fork. Objective-C's
//! `pre_parse_objc` is the walker extractor's own hook: no kernel call reads Objective-C.

mod ccpp;
mod csharp;
mod kotlin;
pub mod pre_parse;
pub use ccpp::pre_parse_objc;
pub use pre_parse::pre_parse;
#[cfg(test)]
mod pre_parse_tests;
