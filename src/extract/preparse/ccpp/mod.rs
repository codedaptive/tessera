//! C and C++'s `preParse` (the fork's `languages/c-cpp.ts`): offset-preserving blanks of the macro shapes
//! tree-sitter cannot read, so the kernel parses the text it parses in the fork. `mask` is what the passes match
//! on, `shared` the passes both languages run, `c` and `cpp` each language's own passes and pipeline.

mod c;
mod cpp;
mod mask;
mod shared;

pub(crate) use c::pre_parse_c;
pub(crate) use cpp::pre_parse_cpp;
