//! `parsed`: a required text column naming an enum variant.

use std::str::FromStr;

use super::text::text;
use crate::row::ColumnSource;
use crate::row::RowError;

/// The variant the text in `column` names. A name the enum does not know is `RowError::UnknownValue`; the fork
/// casts it through unchecked, which a Rust enum cannot hold.
pub(in crate::store::row) fn parsed<T: FromStr, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<T, RowError> {
    let value = text(row, column)?;
    value
        .parse()
        .map_err(|_| RowError::UnknownValue { column, value })
}
