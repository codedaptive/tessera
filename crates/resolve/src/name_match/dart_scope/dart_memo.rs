//! `DartMemo`: Dart's exact-name scope evidence, kept in `ExactNameMemo`.

/// The memos of Dart's library-visibility filters and ranking (fork `name-matcher.ts` and `dart-libraries.ts` at
/// 4fdda779). It holds nothing yet: those filters are not ported. `clear` drops what it holds.
#[derive(Debug, Default)]
pub(crate) struct DartMemo {}
