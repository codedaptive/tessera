//! C, C++ and Objective-C's `preParse` (the fork's `languages/c-cpp.ts` and `languages/objc.ts`): offset-preserving
//! blanks of the macro shapes tree-sitter cannot read, so the parser reads the text it reads in the fork. `mask` is
//! what the passes match on, `shared` the passes the languages share, `c`, `cpp` and `objc` each language's own
//! pipeline.

mod c;
mod cpp;
mod mask;
mod objc;
mod shared;
pub(crate) use c::pre_parse_c;
pub(crate) use cpp::pre_parse_cpp;
pub use objc::pre_parse_objc;
