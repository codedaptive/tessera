//! C#'s `preParse` (the fork's `languages/csharp.ts`).

mod blank_csharp_directives;

pub(crate) use blank_csharp_directives::blank_csharp_directives;

#[cfg(test)]
mod blank_csharp_directives_tests;
