//! `optional_parsed`: an optional text column naming an enum variant.

use std::str::FromStr;

use super::optional_text::optional_text;
use crate::row::ColumnSource;
use crate::row::RowError;

/// The variant the text in `column` names, or `None` when the column is absent or NULL. A name the enum does not
/// know is `RowError::UnknownValue`.
pub(in crate::store::row) fn optional_parsed<T: FromStr, R: ColumnSource + ?Sized>(
    row: &R,
    column: &'static str,
) -> Result<Option<T>, RowError> {
    match optional_text(row, column)? {
        None => Ok(None),
        Some(value) => value
            .parse()
            .map(Some)
            .map_err(|_| RowError::UnknownValue { column, value }),
    }
}
