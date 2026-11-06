//! `blank_razor_in_script`: the fork's `blankRazorInScript` in `src/extraction/razor-script.ts`.

use super::blank_razor::blank_razor;
use ::source_files::js::js_view;

/// The script with Razor blanked, preserving UTF-16 offsets and every carriage return and newline.
pub(crate) fn blank_razor_in_script(units: &[u16]) -> Vec<u16> {
    let mut out = units.to_vec();
    if units.contains(&u16::from(b'@')) {
        blank_razor(&js_view(units), &mut out, 0, units.len());
    }
    out
}
