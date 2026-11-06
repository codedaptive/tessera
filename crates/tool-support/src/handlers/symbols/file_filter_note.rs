//! `file_filter_note`: the note for a `file` argument that matched no definition.

/// The fork's `filterNote`: empty unless the `file` hint matched nothing (`filtered_out`, so every definition was
/// kept), then a blank line and the note saying so.
pub fn file_filter_note(symbol: &str, file: Option<&str>, filtered_out: bool) -> String {
    if !filtered_out {
        return String::new();
    }
    format!(
        "\n\n> **Note:** no definition of \"{symbol}\" matches file \"{}\" — showing all definitions instead.",
        file.unwrap_or("")
    )
}
