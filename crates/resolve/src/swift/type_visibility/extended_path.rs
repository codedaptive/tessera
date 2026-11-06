//! `SwiftTypes::extended_path`: the dotted path an `extension A.B {` names.

use std::sync::OnceLock;

use regex::Regex;

use super::swift_types::SwiftTypes;
use crate::shared::Node;

impl SwiftTypes<'_> {
    /// `extension API.PackageController {` gives `API::PackageController`; `None` for anything but an extension of a
    /// nested type (fork `extendedPath`). Read from the node's line (from its column) and the three after, string
    /// literals emptied.
    pub(super) fn extended_path(&self, node: &Node) -> Option<String> {
        static STRING: OnceLock<Regex> = OnceLock::new();
        static WRITTEN: OnceLock<Regex> = OnceLock::new();
        let string = STRING.get_or_init(|| {
            Regex::new(r#""(?:[^"\\\n]|\\.)*""#).expect("the string pattern is a valid regex")
        });
        let written = WRITTEN.get_or_init(|| {
            Regex::new(r"(?-u:\b)extension\s+((?:[A-Za-z_]\w*\s*\.\s*)+[A-Za-z_]\w*)")
                .expect("the extension pattern is a valid regex")
        });
        if !self.is_extension(node) {
            return None;
        }
        let lines = self.lines_of(&node.file_path)?;
        let at = node.start_line as usize;
        let first = lines.get(at.saturating_sub(1)).map_or("", String::as_str);
        let first = first.get(node.start_column as usize..).unwrap_or("");
        let mut head = vec![first];
        head.extend(lines.iter().skip(at).take(3).map(String::as_str));
        let head = string.replace_all(&head.join(" "), "\"\"").into_owned();
        let found = written.captures(&head)?;
        let path: String = found[1].chars().filter(|c| !c.is_whitespace()).collect();
        Some(path.split('.').collect::<Vec<_>>().join("::"))
    }
}
