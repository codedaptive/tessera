//! `CsharpMemo`: C#'s exact-name scope evidence, kept in `ExactNameMemo`.

/// The memos of C#'s exact-name candidate filters (fork `name-matcher.ts` at 4fdda779). It holds nothing yet: no C#
/// filter is ported. `clear` drops what it holds.
#[derive(Debug, Default)]
pub(crate) struct CsharpMemo {}
