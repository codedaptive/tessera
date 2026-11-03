//! Node's default util.inspect for the fixed { file, error? } warning context.

use super::inspect_config_string::inspect_config_string;

pub(super) fn inspect_config_context(file: &str, error: Option<&str>) -> String {
    let mut properties = vec![format!("file: {}", inspect_config_string(file))];
    if let Some(error) = error {
        properties.push(format!("error: {}", inspect_config_string(error)));
    }
    // Node's compact=3 lookahead reserves entries*2 + opening-brace length + 10 at breakLength=80.
    if properties.iter().map(|entry| entry.encode_utf16().count()).sum::<usize>() + properties.len() * 2 + 11 <= 80
        && !properties.iter().any(|entry| entry.contains('\n'))
    {
        format!("{{ {} }}", properties.join(", "))
    } else {
        format!("{{\n  {}\n}}", properties.join(",\n  "))
    }
}
