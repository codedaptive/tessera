//! `file_filter_note`: the note for a `file` argument that matched no definition.

use super::file_filter_note_text::file_filter_note_text;
use crate::folder::outside_folder_text;

/// The fork's `filterNote`: empty unless the `file` hint matched nothing (`filtered_out`, so every definition was
/// kept), then a blank line and the note saying so. When the hint is a path outside a partial folder (`outside`),
/// the note says that instead (`outside_folder_text`, S-640 item 2), since "no definition matches" would read as if
/// the file held none.
pub fn file_filter_note(symbol: &str, file: Option<&str>, filtered_out: bool, outside: bool) -> String {
    if !filtered_out {
        return String::new();
    }
    let file = file.unwrap_or("");
    if outside {
        return format!(
            "\n\n> **Note:** {} Showing all definitions of \"{symbol}\" instead.",
            outside_folder_text(file)
        );
    }
    format!("\n\n> **Note:** {}", file_filter_note_text(symbol, file))
}
