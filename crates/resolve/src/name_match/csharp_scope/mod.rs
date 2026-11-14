//! C#'s exact-name candidate filter: its memo, kept in `ExactNameMemo`.

mod csharp_memo;
mod csharp_memo_clear;
pub(crate) use csharp_memo::CsharpMemo;
