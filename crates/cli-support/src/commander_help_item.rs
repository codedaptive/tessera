//! One row of commander's help: a term and its wrapped description.

/// The help width commander uses when stdout is not a TTY.
const HELP_WIDTH: usize = 80;

/// The row "  " + `term` padded to `term_width` + "  " + `description`, as commander lays it out at width 80 for
/// the term widths the program help uses. The description is wrapped on spaces into lines of at most
/// 80 - (`term_width` + 4) characters; a word longer than that stays whole on its own line. Continuation lines are
/// indented `term_width` + 4 spaces, and every line ends in "\n". This is not a general port of commander's
/// wrapping: commander skips wrapping when the description box falls below a minimum width, which these widths
/// never reach.
pub(crate) fn commander_help_item(term: &str, term_width: usize, description: &str) -> String {
    let indent = term_width + 4;
    let box_width = HELP_WIDTH.saturating_sub(indent);
    let mut out = format!("  {term:<term_width$}  ");
    let mut line_len = 0;
    for word in description.split(' ') {
        let word_len = word.chars().count();
        if line_len > 0 && line_len + 1 + word_len > box_width {
            out.push('\n');
            out.push_str(&" ".repeat(indent));
            line_len = 0;
        }
        if line_len > 0 {
            out.push(' ');
            line_len += 1;
        }
        out.push_str(word);
        line_len += word_len;
    }
    out.push('\n');
    out
}
